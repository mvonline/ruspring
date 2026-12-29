use crate::generator;
use crate::metadata;
use crate::model::{
    BuildTool, ConfigFormat, GenerationMode, Language, Metadata, Packaging, ProjectConfig,
};
use eframe::egui;

const SPRING_GREEN: egui::Color32 = egui::Color32::from_rgb(109, 179, 63);

pub fn run_gui() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1060.0, 700.0])
            .with_min_inner_size([780.0, 520.0])
            .with_title("ruspring — Spring Boot Initializr"),
        ..Default::default()
    };

    eframe::run_native(
        "ruspring",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(GuiApp::new()))
        }),
    )
    .map_err(|e| format!("GUI error: {e}"))
}

struct GuiApp {
    meta: Metadata,
    cfg: ProjectConfig,
    output_dir_text: String,
    dep_search: String,
    status: String,
    show_preview: bool,
    preview_file_idx: usize,
}

impl GuiApp {
    fn new() -> Self {
        let meta = metadata::load_fast();
        let mut cfg = ProjectConfig::default();
        cfg.boot_version = meta.default_boot_version.clone();
        cfg.java_version = meta.default_java_version.clone();
        let status = format!(
            "Ready ({} dependencies loaded from {})",
            meta.dependencies.len(),
            meta.source
        );
        Self {
            meta,
            output_dir_text: cfg.output_dir.to_string_lossy().to_string(),
            cfg,
            dep_search: String::new(),
            status,
            show_preview: false,
            preview_file_idx: 0,
        }
    }
}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top header bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(" ruspring ")
                        .strong()
                        .size(18.0)
                        .color(egui::Color32::BLACK)
                        .background_color(SPRING_GREEN),
                );
                ui.label(egui::RichText::new("Spring Boot Initializr").size(16.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Sync start.spring.io").clicked() {
                        match metadata::fetch_and_cache() {
                            Ok(m) => {
                                self.status = format!(
                                    "Synced {} deps from start.spring.io",
                                    m.dependencies.len()
                                );
                                self.meta = m;
                            }
                            Err(e) => self.status = format!("Sync failed: {e}"),
                        }
                    }
                    ui.label(
                        egui::RichText::new(format!("source: {}", self.meta.source))
                            .weak()
                            .small(),
                    );
                });
            });
            ui.add_space(6.0);
        });

        // Bottom action bar
        egui::TopBottomPanel::bottom("bottom_bar").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let gen_btn = egui::Button::new(
                        egui::RichText::new("  Generate Project  ")
                            .strong()
                            .color(egui::Color32::BLACK),
                    )
                    .fill(SPRING_GREEN);

                    if ui.add(gen_btn).clicked() {
                        self.cfg.output_dir = self.output_dir_text.clone().into();
                        match generator::generate_project(&self.cfg) {
                            Ok(rep) => {
                                self.status = format!(
                                    "Generated {} ({} files) in {}ms via {}",
                                    rep.target_dir.display(),
                                    rep.file_count,
                                    rep.elapsed_ms,
                                    rep.used_mode
                                );
                            }
                            Err(e) => self.status = format!("Error: {e}"),
                        }
                    }

                    if ui
                        .button(if self.show_preview {
                            "Hide Preview"
                        } else {
                            "Preview Files"
                        })
                        .clicked()
                    {
                        self.show_preview = !self.show_preview;
                    }
                });
            });
            ui.add_space(6.0);
        });

        // Main two-column body
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |cols| {
                // Left column: Project configuration
                egui::ScrollArea::vertical()
                    .id_salt("left_scroll")
                    .show(&mut cols[0], |ui| {
                        ui.heading(egui::RichText::new("Project").color(SPRING_GREEN));
                        ui.horizontal_wrapped(|ui| {
                            for b in BuildTool::ALL {
                                ui.selectable_value(&mut self.cfg.build_tool, *b, b.label());
                            }
                        });
                        ui.add_space(8.0);

                        ui.heading(egui::RichText::new("Language").color(SPRING_GREEN));
                        ui.horizontal_wrapped(|ui| {
                            for l in Language::ALL {
                                ui.selectable_value(&mut self.cfg.language, *l, l.label());
                            }
                        });
                        ui.add_space(8.0);

                        ui.horizontal(|ui| {
                            ui.label("Spring Boot:");
                            egui::ComboBox::from_id_salt("boot_ver")
                                .selected_text(&self.cfg.boot_version)
                                .show_ui(ui, |ui| {
                                    for v in &self.meta.boot_versions {
                                        ui.selectable_value(&mut self.cfg.boot_version, v.clone(), v);
                                    }
                                });

                            ui.add_space(12.0);
                            ui.label("Java:");
                            egui::ComboBox::from_id_salt("java_ver")
                                .selected_text(&self.cfg.java_version)
                                .show_ui(ui, |ui| {
                                    for v in &self.meta.java_versions {
                                        ui.selectable_value(&mut self.cfg.java_version, v.clone(), v);
                                    }
                                });
                        });
                        ui.add_space(10.0);

                        ui.heading(egui::RichText::new("Metadata").color(SPRING_GREEN));
                        egui::Grid::new("meta_grid")
                            .num_columns(2)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                ui.label("Group ID");
                                if ui.text_edit_singleline(&mut self.cfg.group_id).changed() {
                                    self.cfg.recompute_package_name();
                                }
                                ui.end_row();

                                ui.label("Artifact ID");
                                if ui.text_edit_singleline(&mut self.cfg.artifact_id).changed() {
                                    self.cfg.name = self.cfg.artifact_id.clone();
                                    self.cfg.recompute_package_name();
                                }
                                ui.end_row();

                                ui.label("Name");
                                ui.text_edit_singleline(&mut self.cfg.name);
                                ui.end_row();

                                ui.label("Description");
                                ui.text_edit_singleline(&mut self.cfg.description);
                                ui.end_row();

                                ui.label("Package");
                                ui.text_edit_singleline(&mut self.cfg.package_name);
                                ui.end_row();

                                ui.label("Output Dir");
                                ui.text_edit_singleline(&mut self.output_dir_text);
                                ui.end_row();
                            });

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label("Packaging:");
                            for p in Packaging::ALL {
                                ui.selectable_value(&mut self.cfg.packaging, *p, p.label());
                            }
                            ui.add_space(12.0);
                            ui.label("Config:");
                            for c in ConfigFormat::ALL {
                                ui.selectable_value(&mut self.cfg.config_format, *c, c.label());
                            }
                        });

                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label("Engine:");
                            egui::ComboBox::from_id_salt("engine_mode")
                                .selected_text(self.cfg.mode.label())
                                .show_ui(ui, |ui| {
                                    for m in GenerationMode::ALL {
                                        ui.selectable_value(&mut self.cfg.mode, *m, m.label());
                                    }
                                });
                        });
                    });

                // Right column: Dependencies OR Preview
                if self.show_preview {
                    let files = generator::render_offline_files(&self.cfg);
                    cols[1].heading(egui::RichText::new("Live Project Preview").color(SPRING_GREEN));
                    cols[1].horizontal_wrapped(|ui| {
                        for (i, f) in files.iter().enumerate() {
                            if ui
                                .selectable_label(self.preview_file_idx == i, &f.path)
                                .clicked()
                            {
                                self.preview_file_idx = i;
                            }
                        }
                    });
                    cols[1].separator();
                    let idx = self.preview_file_idx.min(files.len().saturating_sub(1));
                    if let Some(f) = files.get(idx) {
                        egui::ScrollArea::both()
                            .id_salt("preview_scroll")
                            .show(&mut cols[1], |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut f.content.as_str())
                                        .code_editor()
                                        .desired_width(f32::INFINITY),
                                );
                            });
                    }
                } else {
                    cols[1].heading(
                        egui::RichText::new(format!(
                            "Dependencies ({} selected)",
                            self.cfg.dependencies.len()
                        ))
                        .color(SPRING_GREEN),
                    );
                    cols[1].add(
                        egui::TextEdit::singleline(&mut self.dep_search)
                            .hint_text("Search dependencies (web, jpa, security, postgres...)")
                            .desired_width(f32::INFINITY),
                    );
                    cols[1].add_space(4.0);

                    // Selected pills
                    if !self.cfg.dependencies.is_empty() {
                        let mut to_remove: Option<String> = None;
                        cols[1].horizontal_wrapped(|ui| {
                            for id in &self.cfg.dependencies {
                                if ui.small_button(format!("{id} ×")).clicked() {
                                    to_remove = Some(id.clone());
                                }
                            }
                        });
                        if let Some(id) = to_remove {
                            self.cfg.dependencies.retain(|x| x != &id);
                        }
                        cols[1].separator();
                    }

                    let filtered: Vec<_> =
                        metadata::filter_dependencies(&self.meta.dependencies, &self.dep_search)
                            .into_iter()
                            .cloned()
                            .collect();

                    egui::ScrollArea::vertical()
                        .id_salt("deps_scroll")
                        .show(&mut cols[1], |ui| {
                            for d in &filtered {
                                let mut checked = self.cfg.dependencies.iter().any(|x| x == &d.id);
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut checked, "").changed() {
                                        if checked {
                                            self.cfg.dependencies.push(d.id.clone());
                                        } else {
                                            self.cfg.dependencies.retain(|x| x != &d.id);
                                        }
                                    }
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.strong(&d.name);
                                            ui.label(egui::RichText::new(&d.id).weak().small());
                                            ui.label(
                                                egui::RichText::new(format!("[{}]", d.group))
                                                    .color(SPRING_GREEN)
                                                    .small(),
                                            );
                                        });
                                        if !d.description.is_empty() {
                                            ui.label(
                                                egui::RichText::new(&d.description).weak().small(),
                                            );
                                        }
                                    });
                                });
                                ui.separator();
                            }
                        });
                }
            });
        });
    }
}
