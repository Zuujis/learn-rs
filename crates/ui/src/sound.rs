//! Plays a lesson's sound. It starts only when asked, and a new one stops the last.

pub(crate) use system::Player;

#[cfg(not(target_arch = "wasm32"))]
mod system {
    use std::num::NonZero;

    use learn_core::{generate::Sound, synth};
    use rodio::{DeviceSinkBuilder, MixerDeviceSink, buffer::SamplesBuffer};

    const RATE: u32 = 44_100;

    const PIANO: &[u8] = include_bytes!("../../../web/sounds/piano.ogg");

    /// The speakers are opened the first time something is played.
    #[derive(Default)]
    pub(crate) struct Player {
        speakers: Option<MixerDeviceSink>,
        playing: Option<rodio::Player>,
    }

    impl Player {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn play(&mut self, sound: &Sound) {
            self.stop();
            if self.speakers.is_none() {
                match DeviceSinkBuilder::open_default_sink() {
                    Ok(mut speakers) => {
                        speakers.log_on_drop(false);
                        self.speakers = Some(speakers);
                    }
                    Err(e) => log::warn!("no sound: {e}"),
                }
            }
            let Some(speakers) = &self.speakers else { return };
            let (Some(one), Some(rate)) = (NonZero::new(1), NonZero::new(RATE)) else { return };
            // The recording is unpacked at the first sound, not while the app opens.
            if !synth::has_piano()
                && let Err(e) = synth::load_piano(PIANO)
            {
                log::warn!("no recorded piano: {e}");
            }
            let playing = rodio::Player::connect_new(speakers.mixer());
            playing.append(SamplesBuffer::new(one, rate, synth::render(sound, RATE)));
            self.playing = Some(playing);
        }

        pub fn stop(&mut self) {
            // Dropping it stops it.
            self.playing = None;
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod system {
    use std::{cell::RefCell, rc::Rc};

    use learn_core::{generate::Sound, synth};
    use wasm_bindgen::{JsCast, closure::Closure};
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode};

    type Shared = Rc<RefCell<Option<AudioContext>>>;

    fn wake(audio: &Shared) {
        let mut audio = audio.borrow_mut();
        if audio.is_none() {
            *audio = AudioContext::new().ok();
        }
        if let Some(audio) = audio.as_ref()
            && audio.state() == AudioContextState::Suspended
        {
            // The promise only says when it woke; nothing waits for that.
            let _ = audio.resume();
        }
    }

    /// The recording is a file beside the page.
    async fn fetch_piano() -> Result<(), String> {
        let (file, version) = synth::piano_file();
        let window = web_sys::window().ok_or("no window")?;
        let fetched = async {
            let request = window.fetch_with_str(&format!("./sounds/{file}?v={version}"));
            let response: web_sys::Response = JsFuture::from(request).await?.dyn_into()?;
            if !response.ok() {
                return Ok(None);
            }
            let buffer = JsFuture::from(response.array_buffer()?).await?;
            Ok::<_, wasm_bindgen::JsValue>(Some(js_sys::Uint8Array::new(&buffer).to_vec()))
        };
        let bytes = fetched.await.map_err(|e| format!("{e:?}"))?.ok_or("the file is not there")?;
        synth::load_piano(&bytes)
    }

    pub(crate) struct Player {
        audio: Shared,
        playing: Option<AudioBufferSourceNode>,
    }

    impl Player {
        /// Some browsers only let a page make sound from inside a tap or key press. The app acts a frame later, so
        /// the audio is woken as each one arrives.
        pub fn new() -> Self {
            let audio = Shared::default();
            if let Some(window) = web_sys::window() {
                let shared = audio.clone();
                let listener = Closure::<dyn FnMut()>::new(move || wake(&shared));
                for event in ["pointerup", "touchend", "keydown"] {
                    let callback = listener.as_ref().unchecked_ref();
                    // Capture, because the app stops these events before they bubble up to the window.
                    let _ = window.add_event_listener_with_callback_and_bool(event, callback, true);
                }
                // The listeners live as long as the page.
                listener.forget();
            }
            // Until it arrives, and if it cannot be had, the synthesized piano plays.
            wasm_bindgen_futures::spawn_local(async {
                if let Err(e) = fetch_piano().await {
                    log::warn!("no recorded piano: {e}");
                }
            });
            Self { audio, playing: None }
        }

        pub fn play(&mut self, sound: &Sound) {
            self.stop();
            wake(&self.audio);
            let audio = self.audio.borrow();
            let Some(audio) = audio.as_ref() else { return };
            let rate = audio.sample_rate();
            let samples = synth::render(sound, rate as u32);
            let Ok(buffer) = audio.create_buffer(1, samples.len().max(1) as u32, rate) else { return };
            if buffer.copy_to_channel(&samples, 0).is_err() {
                return;
            }
            let Ok(source) = audio.create_buffer_source() else { return };
            source.set_buffer(Some(&buffer));
            if source.connect_with_audio_node(&audio.destination()).is_ok() && source.start().is_ok() {
                self.playing = Some(source);
            }
        }

        pub fn stop(&mut self) {
            if let Some(source) = self.playing.take() {
                let source: &AudioScheduledSourceNode = source.as_ref();
                // It may already have finished, which is not a fault.
                let _ = source.stop();
            }
        }
    }
}
