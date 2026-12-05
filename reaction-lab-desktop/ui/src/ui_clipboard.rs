pub trait UiClipboard {
    fn read(&mut self) -> Option<String>;

    fn write(&mut self, text: &str);
}
