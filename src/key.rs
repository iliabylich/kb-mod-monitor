use evdev::LedCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    CapsLock,
    NumLock,
}

impl Key {
    pub(crate) const fn from_evdev_led(code: u16) -> Option<Self> {
        match LedCode(code) {
            LedCode::LED_CAPSL => Some(Self::CapsLock),
            LedCode::LED_NUML => Some(Self::NumLock),
            _ => None,
        }
    }
}
