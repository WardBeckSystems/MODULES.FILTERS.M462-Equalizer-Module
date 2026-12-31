// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M462 front panel: the module's face as the XTM draws it (face.json, written by the XTM's
//! tools/plugin-faces.mjs from Filters.WBSps.ca/web/M462.ts), its keys and knobs on this plugin's parameters.

use crate::plugin::{Params462};
use nih_plug::prelude::*;
use std::sync::{Arc, LazyLock};
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{Bind, Rack, Wiring};

static RACK: LazyLock<Rack> = LazyLock::new(|| Rack::new(include_str!("../face.json")));

pub fn default_state() -> Arc<EguiState> {
    let (w, h) = RACK.size(1.5);
    EguiState::from_size(w, h)
}

struct Wired<'a> {
    p: &'a Params462,
}

impl Wiring for Wired<'_> {
    fn bind(&self, key: &str) -> Option<Bind> {
        let p = self.p;
        Some(match key {
            "eq_in" => Bind::parameter(&p.eq_in),
            "lf_bell" => Bind::parameter(&p.lf_bell),
            "mf_q_high" => Bind::parameter(&p.mf_q_high),
            "hf_bell" => Bind::parameter(&p.hf_bell),
            "lf_hz" => Bind::parameter(&p.lf_hz),
            "mf_hz" => Bind::parameter(&p.mf_hz),
            "hf_hz" => Bind::parameter(&p.hf_hz),
            "lf_gain_db" => Bind::parameter(&p.lf_gain),
            "mf_gain_db" => Bind::parameter(&p.mf_gain),
            "hf_gain_db" => Bind::parameter(&p.hf_gain),
            _ => return None,
        })
    }

    fn meter(&self, name: &str) -> f32 {
        let _ = name;
        0.0
    }
}

pub fn create(params: Arc<Params462>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |ctx, _| wbs_panel::setup(ctx), move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            RACK.show(ui, setter, &Wired { p: &params });
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every knob and key of the face turns one of this plugin's parameters.
    #[test]
    fn the_face_is_wired() {
        let p = Params462::default();
        let w = Wired { p: &p };
        for k in RACK.faces[0].keys() {
            assert!(w.bind(k).is_some(), "{k} has no parameter");
        }
    }
}
