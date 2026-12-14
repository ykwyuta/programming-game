//! しわけマシン: ルールで にもつを わける。れんしゅうの あと、じぶんの ゲームを つくれる

mod art;
mod engine;
mod maker;
mod practice;

use super::{HARBOR, WorkshopArt, WorkshopClear, project_header};
use crate::audio::VoicePlayer;
use eframe::egui::{self, Ui, vec2};

#[derive(Default)]
pub(super) struct SortingMachine {
    making: bool,
    practice: practice::Practice,
    maker: maker::Maker,
}

impl SortingMachine {
    pub(super) fn view_id(&self) -> usize {
        if self.making {
            100 + self.maker.view_id()
        } else {
            self.practice.problem
        }
    }

    /// ごほうびから きたときは れんしゅうへ
    pub(super) fn open_practice(&mut self) {
        self.making = false;
        self.practice.open_next();
    }

    /// 1つでも れんしゅうを クリアしていたら、つくる たなから はじめる
    pub(super) fn open(&mut self) {
        self.open_practice();
        self.making = self.practice.started();
        self.maker.open_shelf();
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        art: &WorkshopArt,
        voice: &mut VoicePlayer,
    ) -> Option<WorkshopClear> {
        if self.making && !self.maker.on_shelf() {
            return self.maker.show(ui, art, voice);
        }
        project_header(ui, "しわけゲーム", &art.wharf, HARBOR);
        ui.horizontal_wrapped(|ui| {
            for (making, label) in [(false, "れんしゅう"), (true, "じぶんの ゲーム")] {
                let tab = egui::Button::new(label)
                    .selected(self.making == making)
                    .min_size(vec2(110.0, 44.0));
                if ui.add(tab).clicked() {
                    self.making = making;
                    self.maker.open_shelf();
                    ui.ctx().request_repaint();
                }
            }
        });
        ui.separator();
        if self.making {
            return self.maker.show(ui, art, voice);
        }
        let (clear, make) = self.practice.show(ui, art, voice);
        if make {
            self.making = true;
            self.maker.open_shelf();
            ui.ctx().request_repaint();
        }
        clear
    }
}
