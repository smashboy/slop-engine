use crate::{descriptor, error};
use engine_conformance::{
    AudioProbe, ProbeResult, ProviderProbe, SoundFixture, VoiceHandle, VoiceSettings, VoiceState,
    VoiceTag,
};
use engine_core::{
    AssetId, HandlePool, ProviderCapability, ProviderCategory, ProviderDescriptor,
    ProviderErrorKind,
};
use std::collections::HashMap;

const ID: &str = "mock_audio";

#[derive(Default)]
pub struct MockAudio {
    active: bool,
    pool: HandlePool<VoiceTag>,
    sounds: HashMap<AssetId, SoundFixture>,
    voices: HashMap<VoiceHandle, VoiceState>,
}

impl MockAudio {
    fn ensure_active(&self) -> ProbeResult<()> {
        if self.active {
            Ok(())
        } else {
            Err(error(
                ID,
                ProviderErrorKind::Runtime,
                "audio is not initialized",
            ))
        }
    }

    fn valid_settings(settings: VoiceSettings) -> ProbeResult<()> {
        if !settings.gain.is_finite()
            || settings.gain < 0.0
            || !settings.pitch.is_finite()
            || settings.pitch <= 0.0
            || settings
                .position
                .is_some_and(|position| !position.is_finite())
        {
            Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid voice settings",
            ))
        } else {
            Ok(())
        }
    }

    fn invalid_voice() -> engine_core::ProviderError {
        error(ID, ProviderErrorKind::Resource, "invalid voice handle")
    }
}

impl ProviderProbe for MockAudio {
    fn descriptor(&self) -> ProviderDescriptor {
        descriptor(
            ID,
            ProviderCategory::Audio,
            &[ProviderCapability::SpatialPlayback],
        )
    }

    fn shutdown(&mut self) {
        self.voices.clear();
        self.sounds.clear();
        self.pool = HandlePool::new();
        self.active = false;
    }
}

impl AudioProbe for MockAudio {
    fn initialize(&mut self) -> ProbeResult<()> {
        self.active = true;
        Ok(())
    }

    fn load_sound(&mut self, sound: &SoundFixture) -> ProbeResult<()> {
        self.ensure_active()?;
        if sound.sample_rate == 0
            || sound.channels == 0
            || sound.samples.is_empty()
            || !sound
                .samples
                .chunks_exact(usize::from(sound.channels))
                .remainder()
                .is_empty()
            || sound.samples.iter().any(|sample| !sample.is_finite())
        {
            return Err(error(
                ID,
                ProviderErrorKind::InvalidInput,
                "invalid PCM sound",
            ));
        }
        if self.sounds.contains_key(&sound.asset) {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "sound already loaded",
            ));
        }
        self.sounds.insert(sound.asset, sound.clone());
        Ok(())
    }

    fn unload_sound(&mut self, asset: AssetId) -> ProbeResult<()> {
        self.ensure_active()?;
        if self.voices.values().any(|voice| voice.asset == asset) {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "sound has active voices",
            ));
        }
        self.sounds
            .remove(&asset)
            .map(|_| ())
            .ok_or_else(|| error(ID, ProviderErrorKind::Resource, "sound is not loaded"))
    }

    fn play(&mut self, asset: AssetId, settings: VoiceSettings) -> ProbeResult<VoiceHandle> {
        self.ensure_active()?;
        Self::valid_settings(settings)?;
        if !self.sounds.contains_key(&asset) {
            return Err(error(
                ID,
                ProviderErrorKind::Resource,
                "sound is not loaded",
            ));
        }
        let voice = self
            .pool
            .allocate()
            .map_err(|_| error(ID, ProviderErrorKind::Resource, "voice capacity exceeded"))?;
        self.voices.insert(
            voice,
            VoiceState {
                asset,
                settings,
                paused: false,
            },
        );
        Ok(voice)
    }

    fn set_voice(&mut self, voice: VoiceHandle, settings: VoiceSettings) -> ProbeResult<()> {
        self.ensure_active()?;
        Self::valid_settings(settings)?;
        self.voices
            .get_mut(&voice)
            .ok_or_else(Self::invalid_voice)?
            .settings = settings;
        Ok(())
    }

    fn set_paused(&mut self, voice: VoiceHandle, paused: bool) -> ProbeResult<()> {
        self.ensure_active()?;
        self.voices
            .get_mut(&voice)
            .ok_or_else(Self::invalid_voice)?
            .paused = paused;
        Ok(())
    }

    fn voice_state(&self, voice: VoiceHandle) -> ProbeResult<VoiceState> {
        self.ensure_active()?;
        self.voices
            .get(&voice)
            .copied()
            .ok_or_else(Self::invalid_voice)
    }

    fn stop(&mut self, voice: VoiceHandle) -> ProbeResult<()> {
        self.ensure_active()?;
        if !self.pool.release(voice) {
            return Err(Self::invalid_voice());
        }
        self.voices.remove(&voice);
        Ok(())
    }
}
