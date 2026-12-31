// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Ward-Beck M462 Equalizer (1974|7).
//!
//! `dsp` is the signal path on its own (used by the Ward-Beck Audio Tap). With the default feature `vst`
//! this crate is also a full VST3 (Virtual Studio Technology 3) / CLAP (CLever Audio Plug-in) plugin whose editor is
//! the M462 front panel.

pub mod dsp;
pub mod eq;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

#[cfg(feature = "vst")]
mod plugin {
    use crate::dsp::{Settings, M462};
    use nih_plug::prelude::*;
    use std::sync::Arc;

    fn frequency(name: &str, value: f32, lowest: f32, highest: f32) -> FloatParam {
        FloatParam::new(name, value, FloatRange::Skewed { min: lowest, max: highest, factor: FloatRange::skew_factor(-1.5) })
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(1))
            .with_string_to_value(formatters::s2v_f32_hz_then_khz())
    }
    fn gain15(name: &str) -> FloatParam {
        FloatParam::new(name, 0.0, FloatRange::Linear { min: -15.0, max: 15.0 })
            .with_unit(" dB")
            .with_value_to_string(formatters::v2s_f32_rounded(1))
    }

    #[derive(Params)]
    pub struct Params462 {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "eqin"]
        pub eq_in: BoolParam,
        #[id = "lfbell"]
        pub lf_bell: BoolParam,
        #[id = "lff"]
        pub lf_hz: FloatParam,
        #[id = "lfg"]
        pub lf_gain: FloatParam,
        #[id = "mfq"]
        pub mf_q_high: BoolParam,
        #[id = "mff"]
        pub mf_hz: FloatParam,
        #[id = "mfg"]
        pub mf_gain: FloatParam,
        #[id = "hfbell"]
        pub hf_bell: BoolParam,
        #[id = "hff"]
        pub hf_hz: FloatParam,
        #[id = "hfg"]
        pub hf_gain: FloatParam,
    }

    impl Default for Params462 {
        fn default() -> Self {
            let defaults = Settings::default();
            Params462 {
                editor_state: crate::editor::default_state(),
                eq_in: BoolParam::new("EQ", defaults.eq_in),
                lf_bell: BoolParam::new("LF BELL", defaults.lf_bell),
                lf_hz: frequency("LF FREQ", defaults.lf_hz, 25.0, 400.0),
                lf_gain: gain15("LF"),
                mf_q_high: BoolParam::new("Q H / L", defaults.mf_q_high),
                mf_hz: frequency("MF FREQ", defaults.mf_hz, 400.0, 5400.0),
                mf_gain: gain15("MF"),
                hf_bell: BoolParam::new("HF BELL", defaults.hf_bell),
                hf_hz: frequency("HF FREQ", defaults.hf_hz, 1600.0, 24000.0),
                hf_gain: gain15("HF"),
            }
        }
    }

    impl Params462 {
        pub fn settings(&self) -> Settings {
            Settings {
                eq_in: self.eq_in.value(),
                lf_bell: self.lf_bell.value(),
                lf_hz: self.lf_hz.value(),
                lf_gain_db: self.lf_gain.value(),
                mf_q_high: self.mf_q_high.value(),
                mf_hz: self.mf_hz.value(),
                mf_gain_db: self.mf_gain.value(),
                hf_bell: self.hf_bell.value(),
                hf_hz: self.hf_hz.value(),
                hf_gain_db: self.hf_gain.value(),
            }
        }

        /// The same settings from plain parameter values looked up by parameter id (boolean 0 / 1, integer and enumeration
        /// as their index): how a host outside nih-plug (the Pro Tools build) drives the DSP (Digital Signal Processing).
        pub fn settings_from(value_of: &dyn Fn(&str) -> f32) -> Settings {
            Settings {
                eq_in: (value_of("eqin") > 0.5),
                lf_bell: (value_of("lfbell") > 0.5),
                lf_hz: value_of("lff"),
                lf_gain_db: value_of("lfg"),
                mf_q_high: (value_of("mfq") > 0.5),
                mf_hz: value_of("mff"),
                mf_gain_db: value_of("mfg"),
                hf_bell: (value_of("hfbell") > 0.5),
                hf_hz: value_of("hff"),
                hf_gain_db: value_of("hfg"),
            }
        }
    }

    /// Starts one check-in with the Audio Tap: module, name, format and version. It lasts until what it gives is dropped.
    /// Why: the tests put a stand-in here, because the real one posts to the Tap a person may be using.
    type StartCheckIn = fn(&str, &str, &str, &str) -> Box<dyn Send>;

    fn start_check_in(model: &str, name: &str, format: &str, version: &str) -> Box<dyn Send> {
        Box::new(wbs_panel::CheckIn::start(model, name, format, version))
    }

    pub struct Plugin {
        params: Arc<Params462>,
        dsp: M462,
        /// The check-in with the Audio Tap on this computer (None until the host first initialises the plug-in).
        check_in: Option<Box<dyn Send>>,
        start_check_in: StartCheckIn,
    }

    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(Params462::default()), dsp: M462::new(48000.0), check_in: None, start_check_in }
        }
    }

    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS M462 Equalizer";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");
        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        type SysExMessage = ();
        type BackgroundTask = ();

        fn params(&self) -> Arc<dyn Params> {
            self.params.clone()
        }
        fn editor(&mut self, _asynchronous_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone())
        }
        fn initialize(&mut self, _layout: &AudioIOLayout, configuration: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
            // once for each instance: a plug-in running in a DAW (Digital Audio Workstation) checks in with the local
            // Audio Tap, so that the Tap can list it (the posts run on their own thread, never the audio thread)
            if self.check_in.is_none() {
                self.check_in = Some((self.start_check_in)("M462", "Equalizer", wbs_panel::format_of(context.plugin_api()), Self::VERSION));
            }
            self.dsp.set_sample_rate(configuration.sample_rate);
            true
        }
        fn reset(&mut self) {
            self.dsp.reset();
        }
        fn process(&mut self, buffer: &mut Buffer, _auxiliary: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set(self.params.settings());
            self.dsp.process(buffer.as_slice());
            ProcessStatus::Normal
        }
    }

    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.m462";
        const CLAP_DESCRIPTION: Option<&'static str> = Some("Ward-Beck M462 Equalizer (1974): sweepable LF, MF and HF with shape and Q switches");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://wardbecksystems.github.io/WBSps.ca/PAGES/M462.html");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Equalizer];
    }

    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-M462-Equaliz";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Eq];
    }

    #[cfg(test)]
    mod settings_from_tests {
        use super::*;

        #[test]
        fn settings_from_matches_settings() {
            let parameters = Params462::default();
            let map = parameters.param_map();
            let value_of = |id: &str| {
                let (_, pointer, _) = map.iter().find(|(name, _, _)| name == id).expect(id);
                unsafe { pointer.unmodulated_plain_value() }
            };
            assert_eq!(format!("{:?}", Params462::settings_from(&value_of)), format!("{:?}", parameters.settings()));
        }
    }

    #[cfg(test)]
    mod check_in_tests {
        use super::*;
        use std::cell::RefCell;

        thread_local! {
            /// What the stand-in was told, in order. Each test has a thread, and so a list, of its own.
            static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        }

        /// Stands where the check-in stands. Dropping it is the stop.
        struct StandIn;

        impl Drop for StandIn {
            fn drop(&mut self) {
                HEARD.with_borrow_mut(|heard| heard.push("stop".into()));
            }
        }

        fn start_stand_in(model: &str, name: &str, format: &str, version: &str) -> Box<dyn Send> {
            HEARD.with_borrow_mut(|heard| heard.push(format!("start: {model}, {name}, {format}, {version}")));
            Box::new(StandIn)
        }

        /// The host, as far as `initialize` asks.
        struct Host;

        impl InitContext<Plugin> for Host {
            fn plugin_api(&self) -> PluginApi {
                PluginApi::Clap
            }
            fn execute(&self, _task: ()) {}
            fn set_latency_samples(&self, _samples: u32) {}
            fn set_current_voice_capacity(&self, _capacity: u32) {}
        }

        #[test]
        fn checks_in_once_from_first_initialise_to_removal() {
            let heard = || HEARD.with_borrow(|heard| heard.clone());
            let mut plugin = Plugin { start_check_in: start_stand_in, ..Plugin::default() };
            assert!(heard().is_empty(), "a plug-in the host only looks at does not check in");
            // a host initialises an instance again at each change of sample rate or block size
            for sample_rate in [44100.0, 48000.0, 96000.0] {
                let configuration = BufferConfig { sample_rate, min_buffer_size: None, max_buffer_size: 512, process_mode: ProcessMode::Realtime };
                assert!(nih_plug::prelude::Plugin::initialize(&mut plugin, &AudioIOLayout::const_default(), &configuration, &mut Host));
                nih_plug::prelude::Plugin::reset(&mut plugin);
            }
            let started = format!("start: M462, Equalizer, CLAP, {}", env!("CARGO_PKG_VERSION"));
            assert_eq!(heard(), [started.clone()]);
            drop(plugin);
            assert_eq!(heard(), [started, "stop".into()]);
        }
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}
