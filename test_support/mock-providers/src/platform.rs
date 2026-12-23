use crate::{descriptor, error};
use engine_conformance::{
    Extent2D, Key, PlatformEvent, PlatformFrame, PlatformProbe, ProbeResult, ProviderProbe,
};
use engine_core::{
    ProviderCapability, ProviderCategory, ProviderDescriptor, ProviderErrorKind, Seconds,
};
use std::collections::BTreeSet;

const ID: &str = "mock_platform";

#[derive(Default)]
pub struct MockPlatform {
    size: Option<Extent2D>,
    elapsed: f32,
    keys_down: BTreeSet<Key>,
    events: Vec<PlatformEvent>,
    close_requested: bool,
    presented: u64,
}

impl MockPlatform {
    fn active(&self) -> ProbeResult<Extent2D> {
        self.size
            .ok_or_else(|| error(ID, ProviderErrorKind::Runtime, "platform is not open"))
    }

    fn validate_size(size: Extent2D) -> ProbeResult<()> {
        if size.width == 0 || size.height == 0 {
            Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "extent must be positive",
            ))
        } else {
            Ok(())
        }
    }
}

impl ProviderProbe for MockPlatform {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor(
            ID,
            ProviderCategory::Platform,
            &[ProviderCapability::Headless],
        )
    }

    fn shutdown(&mut self) {
        *self = Self::default();
    }
}

impl PlatformProbe for MockPlatform {
    fn open(&mut self, size: Extent2D) -> ProbeResult<()> {
        Self::validate_size(size)?;
        self.size = Some(size);
        Ok(())
    }

    fn poll(&mut self) -> ProbeResult<PlatformFrame> {
        let mut size = self.active()?;
        let mut pressed = BTreeSet::new();
        let mut released = BTreeSet::new();
        for event in self.events.drain(..) {
            match event {
                PlatformEvent::KeyDown(key) => {
                    if self.keys_down.insert(key) {
                        pressed.insert(key);
                    }
                }
                PlatformEvent::KeyUp(key) => {
                    if self.keys_down.remove(&key) {
                        released.insert(key);
                    }
                }
                PlatformEvent::Resized(new_size) => size = new_size,
                PlatformEvent::CloseRequested => self.close_requested = true,
            }
        }
        self.size = Some(size);
        let elapsed = std::mem::take(&mut self.elapsed);
        Ok(PlatformFrame {
            size,
            elapsed: Seconds(elapsed),
            keys_down: self.keys_down.clone(),
            keys_pressed: pressed,
            keys_released: released,
            close_requested: self.close_requested,
        })
    }

    fn present(&mut self) -> ProbeResult<u64> {
        self.active()?;
        self.presented += 1;
        Ok(self.presented)
    }

    fn queue_event(&mut self, event: PlatformEvent) -> ProbeResult<()> {
        self.active()?;
        if let PlatformEvent::Resized(size) = event {
            Self::validate_size(size)?;
        }
        self.events.push(event);
        Ok(())
    }

    fn advance_clock(&mut self, elapsed: Seconds) -> ProbeResult<()> {
        self.active()?;
        if !elapsed.0.is_finite() || elapsed.0 < 0.0 || !(self.elapsed + elapsed.0).is_finite() {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid elapsed time",
            ));
        }
        self.elapsed += elapsed.0;
        Ok(())
    }
}
