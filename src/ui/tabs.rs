use crate::editor::tabs::Tabs;
use eframe::egui;

pub enum TabAction {
    New,
    Activate(usize),
    Close(usize),
}

pub fn show(ui: &mut egui::Ui, tabs: &Tabs, reveal_active: bool) -> Option<TabAction> {
    let mut action = None;
    egui::Panel::top("document_tabs")
        .exact_size(ui.spacing().interact_size.y + 24.0)
        .resizable(false)
        .show(ui, |ui| {
            // Reserve a separate track below the tabs instead of overlaying them.
            let mut scroll = egui::style::ScrollStyle::solid();
            scroll.bar_inner_margin = 2.0;
            ui.spacing_mut().scroll = scroll;
            ui.horizontal(|ui| {
                if ui
                    .add(plus_button())
                    .on_hover_text("Nova aba (Ctrl+T)")
                    .clicked()
                {
                    action = Some(TabAction::New);
                }
                ui.separator();
                egui::ScrollArea::horizontal()
                    .id_salt("document_tab_strip")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            for (index, tab) in tabs.items().iter().enumerate() {
                                ui.push_id(tab.editing.generation, |ui| {
                                    let selected = index == tabs.active_index();
                                    let name = if tab.document.path.is_none() {
                                        format!("Sem título {}", tab.editing.generation + 1)
                                    } else {
                                        tab.document.file_name()
                                    };
                                    let short = if name.chars().count() > 24 {
                                        format!("{}…", name.chars().take(23).collect::<String>())
                                    } else {
                                        name.clone()
                                    };
                                    let title = if tab.document.is_dirty() {
                                        format!("● {short}")
                                    } else {
                                        short
                                    };
                                    let hint = tab
                                        .document
                                        .path
                                        .as_ref()
                                        .map_or(name, |path| path.display().to_string());
                                    // One background for the title and its close control.
                                    let mut frame = egui::Frame::new()
                                        .inner_margin(egui::Margin::symmetric(6, 2))
                                        .corner_radius(4)
                                        .begin(ui);
                                    let (response, close) = frame
                                        .content_ui
                                        .horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            let response = ui
                                                .add(button(title).frame(false))
                                                .on_hover_text(hint);
                                            let close =
                                                ui.add(close_button()).on_hover_text("Fechar aba");
                                            (response, close)
                                        })
                                        .inner;
                                    let group = frame.allocate_space(ui);
                                    frame.frame.fill = if selected {
                                        ui.visuals().selection.bg_fill
                                    } else if response.hovered()
                                        || close.hovered()
                                        || group.hovered()
                                    {
                                        ui.visuals().widgets.hovered.weak_bg_fill
                                    } else {
                                        egui::Color32::TRANSPARENT
                                    };
                                    frame.paint(ui);
                                    if selected && reveal_active {
                                        group.scroll_to_me(None);
                                    }
                                    if response.middle_clicked() || close.clicked() {
                                        action = Some(TabAction::Close(index));
                                    } else if response.clicked() {
                                        action = Some(TabAction::Activate(index));
                                    }
                                    ui.add_space(3.0);
                                });
                            }
                        });
                    });
            });
        });
    action
}

fn button(label: String) -> egui::Button<'static> {
    egui::Button::new(label)
        .frame(true)
        .frame_when_inactive(false)
        .stroke(egui::Stroke::NONE)
}

fn close_button() -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new("×").size(12.0))
        .frame(true)
        .frame_when_inactive(false)
        .stroke(egui::Stroke::NONE)
        .min_size(egui::vec2(18.0, 18.0))
}

fn plus_button() -> egui::Button<'static> {
    egui::Button::new(egui::RichText::new("+").size(18.0).strong())
        .frame(true)
        .frame_when_inactive(false)
        .stroke(egui::Stroke::NONE)
        .min_size(egui::vec2(24.0, 24.0))
}
