//! Menu screens: title, level select, settings, pause and end screens.

use super::*;

impl GameState {
    pub(super) fn step_title_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 8;
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.pause_pressed {
            self.should_exit = true;
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => self.start_new_game(),
                1 => {
                    self.screen = GameScreen::GardenTitle;
                    self.menu_cursor = 0;
                }
                2 => {
                    self.screen = GameScreen::LevelSelect;
                    self.menu_cursor = 0;
                }
                3 => {
                    self.screen = GameScreen::HighScores;
                    self.menu_cursor = 0;
                }
                4 => self.screen = GameScreen::Controls,
                5 => {
                    self.settings_return_screen = GameScreen::Title;
                    self.screen = GameScreen::Settings;
                    self.menu_cursor = 0;
                }
                6 => self.request_fullscreen_toggle = true,
                _ => self.should_exit = true,
            }
        }
    }

    pub(super) fn step_level_select(&mut self, input: &InputState) {
        let item_count = StageId::ALL.len() + 1; // all stages + Back
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + item_count - 1) % item_count;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % item_count;
            self.events.push(GameEvent::MenuMove);
        }
        if input.pause_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 2;
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            if self.menu_cursor == StageId::Garden.index() {
                self.screen = GameScreen::GardenTitle;
                self.menu_cursor = 0;
            } else if self.menu_cursor < StageId::ALL.len() {
                self.campaign_mode = false;
                self.campaign_score = 0;
                self.start_stage(StageId::ALL[self.menu_cursor], false);
            } else {
                self.screen = GameScreen::Title;
                self.menu_cursor = 2;
            }
        }
    }

    /// Title page of "Jakobs Garten": play, choose a reached room, or go back.
    pub(super) fn step_garden_title(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 3;
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if self.menu_cursor == 1 {
            let before = self.garden_start_room;
            if input.left_pressed {
                self.garden_start_room = before.saturating_sub(1);
            } else if input.right_pressed {
                self.garden_start_room = (before + 1).min(self.save_data.garden_room);
            }
            if self.garden_start_room != before {
                self.events.push(GameEvent::MenuMove);
            }
        }
        if input.pause_pressed || (input.confirm_pressed && self.menu_cursor == 2) {
            self.screen = GameScreen::Title;
            self.menu_cursor = 1;
            self.events.push(GameEvent::MenuSelect);
        } else if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            self.campaign_mode = false;
            self.campaign_score = 0;
            self.start_stage(StageId::Garden, false);
        }
    }

    pub(super) fn step_high_scores(&mut self, input: &InputState) {
        if input.pause_pressed || input.confirm_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 3;
            self.events.push(GameEvent::MenuSelect);
        }
    }

    pub(super) fn step_controls_screen(&mut self, input: &InputState) {
        if input.pause_pressed || input.confirm_pressed {
            self.screen = GameScreen::Title;
            self.menu_cursor = 4;
            self.events.push(GameEvent::MenuSelect);
        }
    }

    pub(super) fn step_settings_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 6;
        if input.pause_pressed {
            self.screen = self.settings_return_screen;
            self.menu_cursor = 0;
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }

        let delta: i8 = if input.left_pressed {
            -1
        } else if input.right_pressed || input.confirm_pressed {
            1
        } else {
            0
        };
        if delta != 0 {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => {
                    self.save_data.settings.difficulty =
                        self.save_data.settings.difficulty.cycle(delta);
                    self.save_dirty = true;
                }
                1 => {
                    let cur = self.save_data.settings.sfx_volume as i16;
                    let step = if input.left_pressed { -10 } else { 10 };
                    self.save_data.settings.sfx_volume =
                        if input.confirm_pressed && !input.right_pressed && cur >= 100 {
                            0
                        } else {
                            (cur + step).clamp(0, 100) as u8
                        };
                    self.save_dirty = true;
                }
                2 => {
                    let cur = self.save_data.settings.bgm_volume as i16;
                    let step = if input.left_pressed { -10 } else { 10 };
                    self.save_data.settings.bgm_volume =
                        if input.confirm_pressed && !input.right_pressed && cur >= 100 {
                            0
                        } else {
                            (cur + step).clamp(0, 100) as u8
                        };
                    self.save_dirty = true;
                }
                3 => {
                    self.save_data.settings.control_scheme =
                        self.save_data.settings.control_scheme.cycle(delta);
                    self.save_dirty = true;
                }
                4 if input.confirm_pressed => {
                    self.request_asset_reload = true;
                    self.events.push(GameEvent::AssetReloaded);
                }
                5 if input.confirm_pressed => {
                    self.screen = self.settings_return_screen;
                    self.menu_cursor = 0;
                }
                _ => {}
            }
        }
    }

    pub(super) fn step_pause_menu(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 6;
        let resume_screen = self.paused_from_screen;
        if input.pause_pressed {
            self.screen = resume_screen;
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.up_pressed {
            self.menu_cursor = (self.menu_cursor + ITEM_COUNT - 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            match self.menu_cursor {
                0 => self.screen = resume_screen,
                // In the garden only the current room restarts, not the whole run.
                1 if resume_screen == GameScreen::Garden => {
                    self.garden.restart_room();
                    self.screen = resume_screen;
                }
                1 => self.reset_level(),
                2 => {
                    self.settings_return_screen = GameScreen::Paused;
                    self.screen = GameScreen::Settings;
                    self.menu_cursor = 0;
                }
                3 => self.request_fullscreen_toggle = true,
                4 => {
                    self.display.toggle_muted();
                }
                _ => {
                    self.screen = GameScreen::Title;
                    self.menu_cursor = 0;
                    // Offer to continue the garden in the room that was left.
                    if resume_screen == GameScreen::Garden {
                        self.garden_start_room = self.garden.room_index;
                        self.menu_cursor = 1;
                    }
                }
            }
        }
    }

    pub(super) fn step_end_screen(&mut self, input: &InputState) {
        const ITEM_COUNT: usize = 2;
        if input.up_pressed || input.down_pressed {
            self.menu_cursor = (self.menu_cursor + 1) % ITEM_COUNT;
            self.events.push(GameEvent::MenuMove);
        }
        if input.restart_pressed {
            self.reset_level();
            self.events.push(GameEvent::MenuSelect);
            return;
        }
        if input.confirm_pressed {
            self.events.push(GameEvent::MenuSelect);
            if self.menu_cursor == 0 {
                match self.screen {
                    GameScreen::LevelClear if self.campaign_mode => {
                        if let Some(next_stage) = self.current_stage.next() {
                            self.campaign_score += self.score;
                            self.start_stage(next_stage, true);
                        } else {
                            self.start_new_game();
                        }
                    }
                    GameScreen::CampaignClear => self.start_new_game(),
                    _ => self.reset_level(),
                }
            } else {
                self.screen = GameScreen::Title;
                self.menu_cursor = 0;
            }
        }
    }
}
