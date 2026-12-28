use crate::key::Key;

#[derive(Debug, Clone, Copy)]
pub struct KeyboardState {
    caps_lock: bool,
    num_lock: bool,
}

impl KeyboardState {
    pub(crate) const fn empty() -> Self {
        Self {
            caps_lock: false,
            num_lock: false,
        }
    }

    pub(crate) const fn set(&mut self, key: Key, value: bool) {
        match key {
            Key::CapsLock => self.caps_lock = value,
            Key::NumLock => self.num_lock = value,
        }
    }

    pub(crate) fn serialize(self) -> Vec<u8> {
        vec![self.caps_lock_byte(), self.num_lock_byte()]
    }

    pub(crate) fn changes_since(self, old: Self) -> Vec<u8> {
        let mut buf = vec![];
        if self.caps_lock != old.caps_lock {
            buf.push(self.caps_lock_byte());
        }
        if self.num_lock != old.num_lock {
            buf.push(self.num_lock_byte());
        }
        buf
    }

    const fn caps_lock_byte(self) -> u8 {
        if self.caps_lock { b'1' } else { b'0' }
    }

    const fn num_lock_byte(self) -> u8 {
        if self.num_lock { b'3' } else { b'2' }
    }

    pub(crate) const fn or(self, other: Self) -> Self {
        Self {
            caps_lock: self.caps_lock | other.caps_lock,
            num_lock: self.num_lock | other.num_lock,
        }
    }
}
