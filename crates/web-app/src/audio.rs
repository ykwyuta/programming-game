#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceCue {
    Welcome,
    ScratchIntro,
    ThinkingIntro,
    DesignIntro,
    DeviceIntro,
    MoralIntro,
    Clear,
    Wrong,
}

const WAV_WELCOME: &[u8] = include_bytes!("../../../assets/audio/welcome.wav");
const WAV_SCRATCH: &[u8] = include_bytes!("../../../assets/audio/scratch_intro.wav");
const WAV_THINKING: &[u8] = include_bytes!("../../../assets/audio/thinking_intro.wav");
const WAV_DESIGN: &[u8] = include_bytes!("../../../assets/audio/design_intro.wav");
const WAV_DEVICE: &[u8] = include_bytes!("../../../assets/audio/device_intro.wav");
const WAV_MORAL: &[u8] = include_bytes!("../../../assets/audio/moral_intro.wav");
const WAV_CLEAR: &[u8] = include_bytes!("../../../assets/audio/clear.wav");
const WAV_WRONG: &[u8] = include_bytes!("../../../assets/audio/wrong.wav");

fn wav_bytes(cue: VoiceCue) -> &'static [u8] {
    match cue {
        VoiceCue::Welcome => WAV_WELCOME,
        VoiceCue::ScratchIntro => WAV_SCRATCH,
        VoiceCue::ThinkingIntro => WAV_THINKING,
        VoiceCue::DesignIntro => WAV_DESIGN,
        VoiceCue::DeviceIntro => WAV_DEVICE,
        VoiceCue::MoralIntro => WAV_MORAL,
        VoiceCue::Clear => WAV_CLEAR,
        VoiceCue::Wrong => WAV_WRONG,
    }
}

pub struct VoicePlayer {
    pub enabled: bool,
    pub last_cue: Option<VoiceCue>,
    #[cfg(not(target_arch = "wasm32"))]
    _stream: Option<rodio::OutputStream>,
    #[cfg(not(target_arch = "wasm32"))]
    stream_handle: Option<rodio::OutputStreamHandle>,
    #[cfg(not(target_arch = "wasm32"))]
    sink: Option<rodio::Sink>,
}

impl Default for VoicePlayer {
    fn default() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (stream, handle) = match rodio::OutputStream::try_default() {
                Ok((s, h)) => (Some(s), Some(h)),
                Err(_) => (None, None),
            };
            Self {
                enabled: true,
                last_cue: None,
                _stream: stream,
                stream_handle: handle,
                sink: None,
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self {
                enabled: true,
                last_cue: None,
            }
        }
    }
}

impl VoicePlayer {
    pub fn play(&mut self, cue: VoiceCue) {
        self.last_cue = Some(cue);
        if !self.enabled {
            return;
        }
        let bytes = wav_bytes(cue);

        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(ref handle) = self.stream_handle {
                if let Some(old) = self.sink.take() {
                    old.stop();
                }
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    if let Ok(source) = rodio::Decoder::new(std::io::Cursor::new(bytes)) {
                        sink.append(source);
                        self.sink = Some(sink);
                    }
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let array = js_sys::Uint8Array::from(bytes);
            let parts = js_sys::Array::new();
            parts.push(&array.buffer());
            let opts = web_sys::BlobPropertyBag::new();
            opts.set_type("audio/wav");
            if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) {
                if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
                    if let Ok(audio) = web_sys::HtmlAudioElement::new_with_src(&url) {
                        let _ = audio.play();
                    }
                }
            }
        }
    }

    pub fn replay(&mut self) {
        if let Some(cue) = self.last_cue {
            self.play(cue);
        } else {
            self.play(VoiceCue::Welcome);
        }
    }
}
