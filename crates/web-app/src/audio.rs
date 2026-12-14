#[cfg(not(all(target_arch = "wasm32", feature = "external-voice")))]
use std::{collections::HashMap, sync::OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoiceCue {
    Welcome,
    ScratchControls,
    Clear,
    Guide(&'static str),
    Indexed(&'static str, u8),
    Stage(&'static str, u8, u8),
}

#[cfg(not(all(target_arch = "wasm32", feature = "external-voice")))]
const GUIDES: &[u8] = include_bytes!("../../../assets/audio/voice_guides.bin");

enum Clip {
    Embedded {
        bytes: &'static [u8],
        #[cfg(target_arch = "wasm32")]
        mime: &'static str,
    },
    #[cfg(all(target_arch = "wasm32", feature = "external-voice"))]
    External(String),
}

impl Clip {
    fn wav(bytes: &'static [u8]) -> Self {
        Self::Embedded {
            bytes,
            #[cfg(target_arch = "wasm32")]
            mime: "audio/wav",
        }
    }
}

impl VoiceCue {
    fn clip(self) -> Option<Clip> {
        match self {
            Self::Welcome => Some(Clip::wav(include_bytes!(
                "../../../assets/audio/welcome.wav"
            ))),
            Self::ScratchControls => Some(Clip::wav(include_bytes!(
                "../../../assets/audio/scratch_intro.wav"
            ))),
            Self::Clear => Some(Clip::wav(include_bytes!("../../../assets/audio/clear.wav"))),
            Self::Guide(key) => guide_clip(key),
            Self::Indexed(prefix, index) => guide_clip(&format!("{prefix}.{index}")),
            Self::Stage(prefix, level, step) => guide_clip(&format!("{prefix}.{level}.{step}")),
        }
    }
}

#[cfg(all(target_arch = "wasm32", feature = "external-voice"))]
fn guide_clip(key: &str) -> Option<Clip> {
    let directory = option_env!("WEB_GUIDE_DIRECTORY").unwrap_or("audio");
    Some(Clip::External(format!("{directory}/{key}.mp3")))
}

#[cfg(not(all(target_arch = "wasm32", feature = "external-voice")))]
fn guide_clip(key: &str) -> Option<Clip> {
    let (index, clips) = guide_bank()?;
    static OFFSETS: OnceLock<HashMap<&'static str, (usize, usize)>> = OnceLock::new();
    let offsets = OFFSETS.get_or_init(|| {
        index
            .lines()
            .filter_map(|line| {
                let mut fields = line.split('\t');
                let key = fields.next()?;
                let offset = fields.next()?.parse().ok()?;
                let len = fields.next()?.parse().ok()?;
                Some((key, (offset, len)))
            })
            .collect()
    });
    let &(offset, len) = offsets.get(key)?;
    Some(Clip::Embedded {
        bytes: clips.get(offset..offset.checked_add(len)?)?,
        #[cfg(target_arch = "wasm32")]
        mime: "audio/mpeg",
    })
}

#[cfg(not(all(target_arch = "wasm32", feature = "external-voice")))]
fn guide_bank() -> Option<(&'static str, &'static [u8])> {
    let (header, body) = GUIDES.split_at_checked(4)?;
    let length = u32::from_le_bytes(header.try_into().ok()?) as usize;
    let (index, clips) = body.split_at_checked(length)?;
    Some((std::str::from_utf8(index).ok()?, clips))
}

#[cfg(target_arch = "wasm32")]
struct BrowserAudio {
    element: web_sys::HtmlAudioElement,
    object_url: Option<String>,
}

#[cfg(target_arch = "wasm32")]
impl BrowserAudio {
    fn open(clip: Clip) -> Option<Self> {
        let (url, object_url) = match clip {
            Clip::Embedded { bytes, mime } => {
                let array = js_sys::Uint8Array::from(bytes);
                let parts = js_sys::Array::new();
                parts.push(&array.buffer());
                let options = web_sys::BlobPropertyBag::new();
                options.set_type(mime);
                let blob =
                    web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).ok()?;
                let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
                (url.clone(), Some(url))
            }
            #[cfg(feature = "external-voice")]
            Clip::External(url) => (url, None),
        };
        match web_sys::HtmlAudioElement::new_with_src(&url) {
            Ok(element) => Some(Self {
                element,
                object_url,
            }),
            Err(_) => {
                if let Some(url) = object_url {
                    let _ = web_sys::Url::revoke_object_url(&url);
                }
                None
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserAudio {
    fn drop(&mut self) {
        let _ = self.element.pause();
        if let Some(url) = self.object_url.as_deref() {
            let _ = web_sys::Url::revoke_object_url(url);
        }
    }
}

pub struct VoicePlayer {
    pub enabled: bool,
    guide: Option<VoiceCue>,
    last_cue: Option<VoiceCue>,
    #[cfg(not(target_arch = "wasm32"))]
    _stream: Option<rodio::OutputStream>,
    #[cfg(not(target_arch = "wasm32"))]
    stream_handle: Option<rodio::OutputStreamHandle>,
    #[cfg(not(target_arch = "wasm32"))]
    sink: Option<rodio::Sink>,
    #[cfg(target_arch = "wasm32")]
    browser_audio: Option<BrowserAudio>,
}

impl Default for VoicePlayer {
    fn default() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let (stream, handle) = match rodio::OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(_) => (None, None),
        };
        Self {
            enabled: true,
            guide: None,
            last_cue: None,
            #[cfg(not(target_arch = "wasm32"))]
            _stream: stream,
            #[cfg(not(target_arch = "wasm32"))]
            stream_handle: handle,
            #[cfg(not(target_arch = "wasm32"))]
            sink: None,
            #[cfg(target_arch = "wasm32")]
            browser_audio: None,
        }
    }
}

impl VoicePlayer {
    pub fn guide(&mut self, cue: VoiceCue) {
        if self.guide != Some(cue) {
            self.guide = Some(cue);
            if self.last_cue != Some(cue) {
                self.play(cue);
            }
        }
    }

    pub fn reset_guide(&mut self) {
        self.stop();
        self.guide = None;
        self.last_cue = None;
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if enabled {
            self.replay();
        } else {
            self.stop();
        }
    }

    fn stop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.browser_audio = None;
        }
    }

    pub fn play(&mut self, cue: VoiceCue) {
        self.last_cue = Some(cue);
        if !self.enabled {
            return;
        }
        let Some(clip) = cue.clip() else { return };
        self.stop();

        #[cfg(not(target_arch = "wasm32"))]
        if let Some(handle) = &self.stream_handle {
            let Clip::Embedded { bytes } = clip;
            if let Ok(source) = rodio::Decoder::new(std::io::Cursor::new(bytes)) {
                if let Ok(sink) = rodio::Sink::try_new(handle) {
                    sink.append(source);
                    self.sink = Some(sink);
                }
            }
        }

        #[cfg(target_arch = "wasm32")]
        if let Some(audio) = BrowserAudio::open(clip) {
            if let Ok(promise) = audio.element.play() {
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                });
            }
            self.browser_audio = Some(audio);
        }
    }

    pub fn replay(&mut self) {
        self.play(self.last_cue.or(self.guide).unwrap_or(VoiceCue::Welcome));
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn every_script_entry_has_decodable_voicevox_audio() {
        let script = include_str!("../../../assets/audio/voice_script.tsv");
        let mut count = 0;
        for line in script
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
        {
            let (key, _) = line.split_once('\t').unwrap();
            let Clip::Embedded { bytes } =
                guide_clip(key).unwrap_or_else(|| panic!("audio missing for {key}"));
            let mut decoder = rodio::Decoder::new(std::io::Cursor::new(bytes))
                .unwrap_or_else(|error| panic!("audio for {key} cannot be decoded: {error}"));
            assert!(decoder.next().is_some(), "{key} is empty");
            count += 1;
        }
        assert_eq!(count, guide_bank().unwrap().0.lines().count());
    }
}
