use eframe::egui;
use std::path::PathBuf;
use crate::theme;
use crate::tree::render_tree_node;
use crate::types::FileEntry;
use super::RusplorerApp;

impl RusplorerApp {
    pub(crate) fn render_left_panel(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let palette = theme::palette(ctx.style().visuals.dark_mode);
        let mut nav_from_panel: Option<PathBuf> = None;
        egui::SidePanel::left("left_panel")
            .exact_width(self.left_panel_width)
            .resizable(false)
            .frame(egui::Frame::none().fill(palette.surface).stroke(egui::Stroke::new(1.0, palette.border)))
            .show(ctx, |ui| {
                // ── Favorites ────────────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("★ FAVORITES").small().strong().color(palette.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new(egui::RichText::new("+").color(palette.muted)).small().frame(false))
                            .on_hover_text("Add current folder to favorites")
                            .clicked()
                        {
                            if !self.favorites.contains(&self.current_path) {
                                self.favorites.push(self.current_path.clone());
                                self.favorites.sort_by(|a, b| {
                                    let a_name = a.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_else(|| a.to_string_lossy().to_lowercase().into());
                                    let b_name = b.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_else(|| b.to_string_lossy().to_lowercase().into());
                                    a_name.cmp(&b_name)
                                });
                                self.config.favorites = self
                                    .favorites
                                    .iter()
                                    .map(|f| f.to_string_lossy().to_string())
                                    .collect();
                                self.config.save();
                            }
                        }
                    });
                });

                let mut remove_fav: Option<usize> = None;
                for (i, fav) in self.favorites.iter().enumerate() {
                    let name = fav
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| fav.to_string_lossy().to_string());
                    ui.horizontal(|ui| {
                        ui.add_space(8.0);
                        let is_cur = *fav == self.current_path;
                        let label = egui::RichText::new(format!("📁 {name}"))
                            .small()
                            .color(palette.text);
                        let fill = if is_cur { palette.accent_tint } else { egui::Color32::TRANSPARENT };
                        let btn = egui::Button::new(label).fill(fill).frame(false);
                        if ui
                            .add(btn)
                            .on_hover_text(Self::format_path_display(fav))
                            .clicked()
                        {
                            nav_from_panel = Some(fav.clone());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(egui::Button::new(egui::RichText::new("×").small().color(palette.dim)).frame(false)).clicked() {
                                remove_fav = Some(i);
                            }
                        });
                    });
                }
                if let Some(i) = remove_fav {
                    self.favorites.remove(i);
                    self.config.favorites = self
                        .favorites
                        .iter()
                        .map(|f| f.to_string_lossy().to_string())
                        .collect();
                    self.config.save();
                }

                // Visual separator between favorites and folder tree
                ui.add_space(6.0);
                let (separator_rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                ui.painter().rect_filled(separator_rect, 0.0, palette.border);
                ui.add_space(6.0);

                // ── Folder tree ──────────────────────────────────────────
                let dnd_active = self.dnd_active;
                let dnd_drop_target = self.dnd_drop_target_prev.clone(); // use prev for display
                let dnd_sources: Vec<PathBuf> = self.dnd_sources.clone();
                let mut tree_hovered_drop: Option<PathBuf> = None;
                let mut tree_dnd_pressed: Option<PathBuf> = None;
                // Build a map of drive root path → volume label for depth-0 tree nodes.
                let drive_labels: std::collections::HashMap<PathBuf, String> = self.drives_info
                    .iter()
                    .map(|info| (PathBuf::from(&info.drive), info.label.clone()))
                    .collect();

                // Use a child_ui with a strict clip rect so the tree scroll
                // area cannot paint over the favorites section above.
                let tree_available_h = ui.available_height();
                egui::ScrollArea::vertical()
                    .id_source("tree_scroll")
                    .auto_shrink([false, false])
                    .max_height(tree_available_h)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_max_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(egui::RichText::new("DIRECTORY TREE").small().strong().color(palette.muted));
                        ui.add_space(3.0);
                        let drives: Vec<PathBuf> = self
                            .available_drives
                            .iter()
                            .map(PathBuf::from)
                            .collect();
                        let mut tree_right_clicked: Option<(PathBuf, egui::Pos2)> = None;
                        for drive in &drives {
                            render_tree_node(
                                ui,
                                drive,
                                &mut self.tree_expanded,
                                &mut self.tree_children_cache,
                                &mut nav_from_panel,
                                &self.current_path.clone(),
                                0,
                                dnd_active,
                                &dnd_sources,
                                &dnd_drop_target,
                                &mut tree_hovered_drop,
                                &mut tree_right_clicked,
                                &self.context_menu_tree_highlight.clone(),
                                &mut tree_dnd_pressed,
                                &drive_labels,
                            );
                        }
                        if let Some((rclick_path, rclick_pos)) = tree_right_clicked {
                            let name = rclick_path
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| rclick_path.to_string_lossy().to_string());
                            self.show_context_menu = true;
                            self.show_bg_context_menu = false;
                            self.context_menu_entry = Some(FileEntry {
                                name,
                                is_dir: true,
                                size: 0,
                                modified: None,
                            });
                            // Override current_path so the context menu resolves the full path
                            // by joining current_path + name. Since rclick_path already IS the
                            // full path, set current_path to its parent temporarily — or better,
                            // store the full path directly.
                            self.context_menu_tree_path = Some(rclick_path.clone());
                            self.context_menu_tree_highlight = Some(rclick_path.clone());
                            self.context_menu_position = rclick_pos;
                            // Snapshot: just this one tree path
                            self.context_menu_selection = vec![rclick_path];
                        }
                    });
                if let Some(target) = tree_hovered_drop {
                    self.dnd_drop_target = Some(target);
                }

                // ── Tree folder drag-and-drop initiation ─────────────────
                // Cross-check with hardware key state to avoid ghost drags
                // caused by stale egui button state after a blocking OLE
                // DoDragDrop call (the real WM_LBUTTONUP is consumed by OLE).
                let egui_lmb = ctx.input(|i| i.pointer.primary_down());
                let primary_down = if egui_lmb {
                    #[cfg(windows)] {
                        use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
                        let s = unsafe { GetAsyncKeyState(0x01) };
                        s & (0x8000u16 as i16) != 0
                    }
                    #[cfg(not(windows))] { true }
                } else { false };

                // Record where the pointer first pressed down on a tree node.
                if let Some(pressed_path) = tree_dnd_pressed {
                    if primary_down && !self.dnd_active && self.dnd_suppress == 0
                        && self.tree_dnd_start_pos.is_none()
                    {
                        self.tree_dnd_start_pos = ctx.input(|i| i.pointer.hover_pos());
                        self.tree_dnd_source = Some(pressed_path);
                    }
                }

                // Clear tracking when the button is released without activating DnD,
                // OR when another DnD (file list / thumbnails) became active after we
                // recorded a press on a tree node — that press was not a tree drag.
                if (!primary_down && !self.dnd_active) || (self.dnd_active && self.tree_dnd_source.is_some() && self.dnd_sources.first() != self.tree_dnd_source.as_ref()) {
                    self.tree_dnd_start_pos = None;
                    self.tree_dnd_source = None;
                }

                // Activate DnD once the pointer has moved far enough.
                if let Some(src) = self.tree_dnd_source.clone() {
                    if primary_down && !self.dnd_active {
                        if let (Some(start), Some(cur)) = (
                            self.tree_dnd_start_pos,
                            ctx.input(|i| i.pointer.hover_pos()),
                        ) {
                            if start.distance(cur) > 5.0 {
                                let name = src
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| src.to_string_lossy().into_owned());
                                self.dnd_sources = vec![src];
                                self.dnd_label = format!("\u{1F4C1} {}", name);
                                self.dnd_active = true;
                                self.dnd_is_right_click = false;
                                self.dnd_from_tree = true;
                                self.tree_dnd_start_pos = None;
                                self.tree_dnd_source = None;
                            }
                        }
                    }
                }
            });
        nav_from_panel
    }
}
