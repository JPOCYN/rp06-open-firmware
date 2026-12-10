#![no_std]
#![forbid(unsafe_code)]

/// An optical identification code after the sensor adapter decodes it.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Oid(pub u32);

/// An identifier interpreted by the book storage and audio adapters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClipId(pub u32);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Page {
    pub oid: Oid,
    pub clip: ClipId,
}

#[derive(Clone, Copy, Debug)]
pub struct Book<'a> {
    pub cover: Oid,
    pub pages: &'a [Page],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CatalogError {
    CoversOutOfOrder,
    PagesOutOfOrder { cover: Oid },
    PageConflictsWithCover { oid: Oid },
}

/// The board supplies an immutable, validated catalog over locally available books.
#[derive(Clone, Copy, Debug)]
pub struct Catalog<'a> {
    books: &'a [Book<'a>],
}

impl<'a> Catalog<'a> {
    pub fn new(books: &'a [Book<'a>]) -> Result<Self, CatalogError> {
        if books.windows(2).any(|pair| pair[0].cover >= pair[1].cover) {
            return Err(CatalogError::CoversOutOfOrder);
        }
        let catalog = Self { books };
        for book in books {
            if book.pages.windows(2).any(|pair| pair[0].oid >= pair[1].oid) {
                return Err(CatalogError::PagesOutOfOrder { cover: book.cover });
            }
            for page in book.pages {
                if catalog.find_book(page.oid).is_some() {
                    return Err(CatalogError::PageConflictsWithCover { oid: page.oid });
                }
            }
        }
        Ok(catalog)
    }

    fn find_book(&self, cover: Oid) -> Option<usize> {
        self.books
            .binary_search_by_key(&cover, |book| book.cover)
            .ok()
    }

    fn find_clip(&self, selected: usize, oid: Oid) -> Option<ClipId> {
        let pages = self.books[selected].pages;
        let position = pages.binary_search_by_key(&oid, |page| page.oid).ok()?;
        Some(pages[position].clip)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartupSound {
    Beep,
    Silent,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Settings {
    pub startup_sound: StartupSound,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            startup_sound: StartupSound::Beep,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tone {
    pub frequency_hz: u16,
    pub duration_ms: u16,
}

pub const READY_TONE: Tone = Tone {
    frequency_hz: 880,
    duration_ms: 80,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    PowerOn,
    PowerOff,
    SensorReady,
    SensorLost,
    /// Report readiness only after the catalog and local book storage are usable.
    StorageReady,
    StorageLost,
    Tap(Oid),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Off,
    Starting,
    Ready,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    /// Queue this tone only while audio is idle. Later book audio may interrupt it.
    PlayReadyTone(Tone),
    /// Stop playback for the previous book and select the new book.
    SelectBook(Oid),
    /// Start local book audio with priority over the ready tone.
    PlayClip(ClipId),
    StopAudio,
}

/// An event-driven controller. Board adapters serialize inputs and run the returned
/// actions asynchronously. Audio completion is deliberately absent from readiness.
#[derive(Debug)]
pub struct Reader<'a> {
    catalog: Catalog<'a>,
    settings: Settings,
    powered: bool,
    sensor_ready: bool,
    storage_ready: bool,
    announced: bool,
    selected: Option<usize>,
}

impl<'a> Reader<'a> {
    pub fn new(catalog: Catalog<'a>, settings: Settings) -> Self {
        Self {
            catalog,
            settings,
            powered: false,
            sensor_ready: false,
            storage_ready: false,
            announced: false,
            selected: None,
        }
    }

    pub fn replace_catalog(&mut self, catalog: Catalog<'a>) -> Option<Action> {
        let stop = self.storage_ready;
        self.catalog = catalog;
        self.storage_ready = false;
        self.selected = None;
        stop.then_some(Action::StopAudio)
    }

    pub fn state(&self) -> State {
        if !self.powered {
            State::Off
        } else if self.sensor_ready && self.storage_ready {
            State::Ready
        } else {
            State::Starting
        }
    }

    pub fn handle(&mut self, event: Event) -> Option<Action> {
        if !self.powered {
            self.powered = event == Event::PowerOn;
            return None;
        }

        match event {
            Event::PowerOn => None,
            Event::PowerOff => {
                self.powered = false;
                self.sensor_ready = false;
                self.storage_ready = false;
                self.announced = false;
                self.selected = None;
                Some(Action::StopAudio)
            }
            Event::SensorReady => {
                self.sensor_ready = true;
                self.announce_ready()
            }
            Event::StorageReady => {
                self.storage_ready = true;
                self.announce_ready()
            }
            Event::SensorLost => {
                let stop = self.sensor_ready && self.storage_ready;
                self.sensor_ready = false;
                stop.then_some(Action::StopAudio)
            }
            Event::StorageLost => {
                let stop = self.storage_ready;
                self.storage_ready = false;
                self.selected = None;
                stop.then_some(Action::StopAudio)
            }
            Event::Tap(oid) => self.read(oid),
        }
    }

    fn announce_ready(&mut self) -> Option<Action> {
        if self.state() != State::Ready || self.announced {
            return None;
        }
        self.announced = true;
        (self.settings.startup_sound == StartupSound::Beep)
            .then_some(Action::PlayReadyTone(READY_TONE))
    }

    fn read(&mut self, oid: Oid) -> Option<Action> {
        if self.state() != State::Ready {
            return None;
        }
        if let Some(index) = self.catalog.find_book(oid) {
            self.selected = Some(index);
            return Some(Action::SelectBook(oid));
        }
        self.catalog
            .find_clip(self.selected?, oid)
            .map(Action::PlayClip)
    }
}
