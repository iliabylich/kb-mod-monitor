use crate::{all_devices::AllDevices, inotify::INotify, keyboard::KeyboardState};
use anyhow::Result;
use pollsendd::Service;
use rustix::event::{PollFd, PollFlags};
use std::os::fd::AsRawFd;

pub struct KbModService {
    devices: AllDevices,
    kb_state: KeyboardState,
    inotify: INotify,
}

impl Service<1> for KbModService {
    type Error = KbModServiceError;

    fn pollfds(&mut self) -> Result<impl Iterator<Item = PollFd<'_>>, Self::Error> {
        Ok(self.devices.pollfds().chain([self.inotify.pollfd()]))
    }

    fn owns_fd(&self, fd: i32) -> bool {
        self.devices.contains(fd) || self.inotify.as_raw_fd() == fd
    }

    fn on_readable(
        &mut self,
        fd: i32,
        mut broadcast: impl FnMut(&[u8]),
    ) -> Result<(), Self::Error> {
        if fd == self.inotify.as_raw_fd() {
            self.inotify.drain()?;
            let (devices, kb_state) = AllDevices::new()?;
            self.devices = devices;
            self.kb_state = kb_state;
        } else if self.devices.contains(fd) {
            let old = self.kb_state;
            self.devices.drain(fd, &mut self.kb_state);
            let buf = self.kb_state.changes_since(old);
            if !buf.is_empty() {
                log::trace!("State: {old:?} -> {:?}", self.kb_state);
                (broadcast)(&buf);
            }
        }
        Ok(())
    }

    fn on_writable(&mut self, _fd: i32, _broadcast: impl FnMut(&[u8])) -> Result<(), Self::Error> {
        Ok(())
    }

    fn on_poll_error(&mut self, fd: i32, revents: PollFlags) -> Result<(), Self::Error> {
        if self.devices.contains(fd) {
            log::info!("Keyboard (fd={fd}) is gone: got revents {revents:?}, removing it");
            self.devices.remove(fd);
            return Ok(());
        }

        Err(anyhow::anyhow!("KbMod poll error: got revents {revents:?} for FD {fd}").into())
    }

    fn on_client_connected(&mut self, mut write: impl FnMut(Vec<u8>)) -> Result<(), Self::Error> {
        let buf = self.kb_state.serialize();
        (write)(buf);
        Ok(())
    }

    fn on_client_request(&mut self, _request: [u8; 1]) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl KbModService {
    pub(crate) fn new() -> Result<Self> {
        let (devices, kb_state) = AllDevices::new()?;
        let inotify = INotify::new()?;
        Ok(Self {
            devices,
            kb_state,
            inotify,
        })
    }
}

pub struct KbModServiceError(anyhow::Error);
impl std::fmt::Display for KbModServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::fmt::Debug for KbModServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}
impl core::error::Error for KbModServiceError {}
impl From<anyhow::Error> for KbModServiceError {
    fn from(err: anyhow::Error) -> Self {
        Self(err)
    }
}
