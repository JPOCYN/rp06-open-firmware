use rp06_open_firmware::{
    Action, Book, Catalog, CatalogError, ClipId, Event, Oid, Page, Reader, Settings, StartupSound,
    State, READY_TONE,
};

const BOOKS: &[Book<'static>] = &[
    Book {
        cover: Oid(100),
        pages: &[
            Page {
                oid: Oid(5),
                clip: ClipId(1005),
            },
            Page {
                oid: Oid(10),
                clip: ClipId(1010),
            },
        ],
    },
    Book {
        cover: Oid(200),
        pages: &[Page {
            oid: Oid(5),
            clip: ClipId(2005),
        }],
    },
];

fn reader(sound: StartupSound) -> Reader<'static> {
    Reader::new(
        Catalog::new(BOOKS).unwrap(),
        Settings {
            startup_sound: sound,
        },
    )
}

#[test]
fn both_devices_are_required_and_audio_completion_is_independent() {
    for (first, second) in [
        (Event::SensorReady, Event::StorageReady),
        (Event::StorageReady, Event::SensorReady),
    ] {
        let mut pen = reader(StartupSound::Beep);
        assert_eq!(pen.handle(first), None);
        assert_eq!(pen.state(), State::Off);
        assert_eq!(pen.handle(Event::PowerOn), None);
        assert_eq!(pen.handle(first), None);
        assert_eq!(pen.state(), State::Starting);
        assert_eq!(pen.handle(Event::Tap(Oid(100))), None);
        assert_eq!(pen.handle(second), Some(Action::PlayReadyTone(READY_TONE)));
        assert_eq!(pen.state(), State::Ready);
        assert_eq!(pen.handle(Event::Tap(Oid(5))), None);
        assert_eq!(
            pen.handle(Event::Tap(Oid(100))),
            Some(Action::SelectBook(Oid(100)))
        );
        assert_eq!(
            pen.handle(Event::Tap(Oid(5))),
            Some(Action::PlayClip(ClipId(1005)))
        );
        assert_eq!(pen.handle(first), None);
        assert_eq!(pen.handle(second), None);
    }
}

#[test]
fn book_selection_disambiguates_shared_codes() {
    let mut pen = reader(StartupSound::Silent);
    pen.handle(Event::PowerOn);
    pen.handle(Event::SensorReady);
    assert_eq!(pen.handle(Event::StorageReady), None);
    assert_eq!(pen.state(), State::Ready);
    assert_eq!(
        pen.handle(Event::Tap(Oid(100))),
        Some(Action::SelectBook(Oid(100)))
    );
    assert_eq!(
        pen.handle(Event::Tap(Oid(5))),
        Some(Action::PlayClip(ClipId(1005)))
    );
    assert_eq!(
        pen.handle(Event::Tap(Oid(200))),
        Some(Action::SelectBook(Oid(200)))
    );
    assert_eq!(
        pen.handle(Event::Tap(Oid(5))),
        Some(Action::PlayClip(ClipId(2005)))
    );
    assert_eq!(pen.handle(Event::Tap(Oid(10))), None);
}

#[test]
fn storage_loss_and_replacement_require_a_new_book_selection() {
    let mut pen = reader(StartupSound::Beep);
    pen.handle(Event::PowerOn);
    pen.handle(Event::SensorReady);
    pen.handle(Event::StorageReady);
    pen.handle(Event::Tap(Oid(100)));
    assert_eq!(pen.handle(Event::StorageLost), Some(Action::StopAudio));
    assert_eq!(pen.state(), State::Starting);
    assert_eq!(pen.handle(Event::StorageReady), None);
    assert_eq!(pen.handle(Event::Tap(Oid(5))), None);
    pen.handle(Event::Tap(Oid(100)));
    assert_eq!(
        pen.replace_catalog(Catalog::new(&[]).unwrap()),
        Some(Action::StopAudio)
    );
    assert_eq!(pen.state(), State::Starting);
    assert_eq!(pen.handle(Event::StorageReady), None);
    assert_eq!(pen.handle(Event::Tap(Oid(100))), None);
}

#[test]
fn sensor_loss_pauses_reading_and_power_off_restarts_boot() {
    let mut pen = reader(StartupSound::Beep);
    pen.handle(Event::PowerOn);
    pen.handle(Event::StorageReady);
    pen.handle(Event::SensorReady);
    pen.handle(Event::Tap(Oid(100)));
    assert_eq!(pen.handle(Event::SensorLost), Some(Action::StopAudio));
    assert_eq!(pen.handle(Event::Tap(Oid(5))), None);
    assert_eq!(pen.handle(Event::SensorReady), None);
    assert_eq!(
        pen.handle(Event::Tap(Oid(5))),
        Some(Action::PlayClip(ClipId(1005)))
    );
    assert_eq!(pen.handle(Event::PowerOff), Some(Action::StopAudio));
    assert_eq!(pen.state(), State::Off);
    pen.handle(Event::PowerOn);
    pen.handle(Event::SensorReady);
    assert_eq!(pen.state(), State::Starting);
    assert_eq!(
        pen.handle(Event::StorageReady),
        Some(Action::PlayReadyTone(READY_TONE))
    );
    assert_eq!(pen.handle(Event::Tap(Oid(5))), None);
}

#[test]
fn catalog_rejects_ambiguous_or_unsorted_entries() {
    let duplicate = [BOOKS[0], BOOKS[0]];
    assert_eq!(
        Catalog::new(&duplicate).unwrap_err(),
        CatalogError::CoversOutOfOrder
    );
    let reversed = [BOOKS[0].pages[1], BOOKS[0].pages[0]];
    let books = [Book {
        cover: Oid(100),
        pages: &reversed,
    }];
    assert_eq!(
        Catalog::new(&books).unwrap_err(),
        CatalogError::PagesOutOfOrder { cover: Oid(100) }
    );
    let page = [Page {
        oid: Oid(200),
        clip: ClipId(1),
    }];
    let books = [
        Book {
            cover: Oid(100),
            pages: &page,
        },
        BOOKS[1],
    ];
    assert_eq!(
        Catalog::new(&books).unwrap_err(),
        CatalogError::PageConflictsWithCover { oid: Oid(200) }
    );
}
