use arboard::Clipboard;
use reaction_lab_ui::UiClipboard;

pub(crate) struct SystemClipboard {
    clipboard: Clipboard,
}

impl SystemClipboard {
    pub(crate) fn open() -> Option<Self> {
        Clipboard::new().ok().map(|clipboard| Self { clipboard })
    }
}

impl UiClipboard for SystemClipboard {
    fn read(&mut self) -> Option<String> {
        self.clipboard.get_text().ok()
    }

    fn write(&mut self, text: &str) {
        let written = self.clipboard.set_text(text);

        drop(written);
    }
}
