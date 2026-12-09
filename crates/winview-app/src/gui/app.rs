// winview-app/src/gui/app.rs

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;

use winview_core::model::InspectionStatus;

use winview_core::RegistryReader;

use super::inspection::InspectionState;

use super::advanced::AdvancedBrowser;
use super::diagnostics::ErrorPager;
use super::export::ExportBrowser;
use super::folder_types::FolderBrowser;
use super::overview::show_overview;
use super::registry_browser::RegistryBrowser;
use super::style::{
    helpers, ThemeColors, BACKGROUND, CARD_GAP, CONTENT_PADDING, NAV_WIDTH, SIDEBAR,
    SIDEBAR_BREAKPOINT,
};

#[derive(Default, PartialEq, Eq, Copy, Clone)]
enum InspectorPage {
    #[default]
    Overview,
    FolderTypes,
    Advanced,
    RegistryBrowser,
}

#[derive(Default)]
pub struct WinViewApp {
    inspection: InspectionState,
    page: InspectorPage,
    folder_browser: FolderBrowser,
    registry_browser: RegistryBrowser,
    advanced_browser: AdvancedBrowser,
    global_error_pager: ErrorPager,
    export_browser: ExportBrowser,
    show_export_panel: bool,
    style_configured: bool,
}

impl eframe::App for WinViewApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.style_configured {
            super::style::configure_style(ui.ctx());
            self.style_configured = true;
        }

        self.inspection.poll();
        self.export_browser.poll();

        let available_width = ui.available_width();
        let is_wide = available_width >= SIDEBAR_BREAKPOINT;

        if is_wide {
            egui::Panel::left("navigation_sidebar")
                .exact_size(NAV_WIDTH)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(SIDEBAR)
                        .inner_margin(egui::Margin::same(8)),
                )
                .show(ui, |ui| {
                    self.show_sidebar(ui);
                });
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(egui::Margin::same(CONTENT_PADDING)),
            )
            .show(ui, |ui| {
                self.show_main_content(ui, is_wide);
            });

        if self.export_browser.is_running() {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }
}

impl WinViewApp {
    fn show_sidebar(&mut self, ui: &mut egui::Ui) {
        let colors = ThemeColors::from_style(ui.style());

        ui.vertical(|ui| {
            ui.add_space(16.0);

            // Application title - 19pt bold
            ui.label(
                egui::RichText::new("WinViewRs")
                    .size(19.0)
                    .strong()
                    .color(colors.text),
            );

            ui.add_space(2.0);

            // Subtitle
            ui.label(
                egui::RichText::new("Explorer inspector")
                    .size(12.0)
                    .color(colors.secondary),
            );

            ui.add_space(24.0);

            // Navigation items
            let nav_items = [
                (InspectorPage::Overview, "Overview"),
                (InspectorPage::FolderTypes, "Folder types"),
                (InspectorPage::Advanced, "Advanced settings"),
                (InspectorPage::RegistryBrowser, "Registry browser"),
            ];

            for (page, label) in nav_items {
                let selected = self.page == page;
                if helpers::navigation_row(ui, selected, label).clicked() {
                    self.page = page;
                }
                ui.add_space(4.0);
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);

            // Read-only indicator anchored near bottom
            ui.label(
                egui::RichText::new("Read-only mode")
                    .size(12.0)
                    .color(colors.secondary),
            );
        });
    }

    fn show_main_content(&mut self, ui: &mut egui::Ui, is_wide: bool) {
        if !is_wide {
            self.show_compact_navigation(ui);
        }

        // Extract the inspection state kind first to avoid borrow issues
        let state_kind = self.inspection.kind();

        match state_kind {
            super::inspection::InspectionStateKind::Idle => {
                self.show_idle_state(ui);
            }
            super::inspection::InspectionStateKind::Loading => {
                self.show_loading_state(ui);
            }
            super::inspection::InspectionStateKind::Finished => {
                // Use a block to limit the borrow scope
                let result = match &self.inspection {
                    super::inspection::InspectionState::Finished(r) => r.clone(),
                    _ => unreachable!(),
                };
                self.show_inspection_results(ui, &result);
            }
            super::inspection::InspectionStateKind::Error => {
                let error = match &self.inspection {
                    super::inspection::InspectionState::Error(e) => e.clone(),
                    _ => unreachable!(),
                };
                self.show_error_state(ui, &error);
            }
        }
    }

    fn show_compact_navigation(&mut self, ui: &mut egui::Ui) {
        let colors = ThemeColors::from_style(ui.style());

        ui.horizontal_wrapped(|ui| {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("WinViewRs")
                    .size(18.0)
                    .strong()
                    .color(colors.text),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Read-only")
                    .size(11.0)
                    .color(colors.secondary),
            );
        });

        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            let nav_items = [
                (InspectorPage::Overview, "Overview"),
                (InspectorPage::FolderTypes, "Folder types"),
                (InspectorPage::Advanced, "Advanced"),
                (InspectorPage::RegistryBrowser, "Registry"),
            ];

            for (page, label) in nav_items {
                let selected = self.page == page;
                if helpers::nav_item_small(ui, selected, label).clicked() {
                    self.page = page;
                }
                ui.add_space(4.0);
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
    }

    fn show_idle_state(&mut self, ui: &mut egui::Ui) {
        let colors = ThemeColors::from_style(ui.style());

        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.label(
                egui::RichText::new(
                    "Run an inspection to read your current Explorer configuration.",
                )
                .size(15.0)
                .color(colors.secondary),
            );
            ui.add_space(24.0);
            if ui
                .add_enabled(true, egui::Button::new("Run inspection"))
                .clicked()
            {
                self.start_inspection();
            }
        });
    }

    fn show_loading_state(&mut self, ui: &mut egui::Ui) {
        let colors = ThemeColors::from_style(ui.style());

        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("Reading registry configuration...")
                        .size(15.0)
                        .color(colors.text),
                );
            });
        });
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }

    fn show_error_state(&mut self, ui: &mut egui::Ui, error: &str) {
        let colors = ThemeColors::from_style(ui.style());

        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.heading(egui::RichText::new("Inspection failed").color(colors.accent));
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(error)
                    .size(14.0)
                    .color(colors.secondary),
            );
            ui.add_space(24.0);
            if ui
                .add_enabled(true, egui::Button::new("Try again"))
                .clicked()
            {
                self.start_inspection();
            }
        });
    }

    fn show_inspection_results(
        &mut self,
        ui: &mut egui::Ui,
        result: &super::inspection::CapturedInspection,
    ) {
        let snapshot = &result.snapshot;
        let overview = &result.overview;

        // Main toolbar: page title + subtitle on left, Export/Refresh on right
        self.show_toolbar(ui, snapshot, result);

        ui.add_space(16.0);

        // Summary cards row
        self.show_summary_cards(ui, result);

        ui.add_space(16.0);

        // Page content in scroll area
        egui::ScrollArea::vertical()
            .id_salt("main_content_scroll")
            .show(ui, |ui| match self.page {
                InspectorPage::Overview => {
                    show_overview(ui, overview, result);
                    self.global_error_pager
                        .show(ui, "Global inspection errors", &snapshot.errors);
                }
                InspectorPage::FolderTypes => {
                    self.folder_browser.show(ui, snapshot, &result.folder_index);
                }
                InspectorPage::Advanced => {
                    self.advanced_browser.show(ui, &snapshot.advanced);
                }
                InspectorPage::RegistryBrowser => {
                    self.registry_browser.show(ui, snapshot);
                }
            });
    }

    fn show_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &Arc<winview_core::model::InspectionSnapshot>,
        _result: &super::inspection::CapturedInspection,
    ) {
        let loading = self.inspection.is_loading();
        let exporting = self.export_browser.is_running();
        let disabled = loading || exporting;

        // Page titles and subtitles per page
        let (title, subtitle) = match self.page {
            InspectorPage::Overview => ("Overview", "Inspection summary and system information"),
            InspectorPage::FolderTypes => ("Folder types", "Captured FolderTypes registry records"),
            InspectorPage::Advanced => ("Advanced settings", "Captured Advanced Explorer settings"),
            InspectorPage::RegistryBrowser => {
                ("Registry browser", "Captured registry domains and values")
            }
        };

        let available_width = ui.available_width();
        let narrow = available_width < 600.0;

        if narrow {
            // Stacked layout: header above buttons
            ui.vertical(|ui| {
                helpers::page_header(ui, title, subtitle);

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    let button_label = if loading {
                        "Inspecting..."
                    } else if matches!(&self.inspection, InspectionState::Idle) {
                        "Run inspection"
                    } else {
                        "Refresh inspection"
                    };

                    if helpers::primary_button(ui, button_label, !disabled).clicked() {
                        self.start_inspection();
                    }

                    ui.add_space(8.0);

                    if helpers::secondary_button(ui, "Export JSON", !disabled).clicked() {
                        self.show_export_panel = !self.show_export_panel;
                        if self.show_export_panel {
                            // Don't reset export state when opening panel
                        }
                    }
                });
            });
        } else {
            // Side-by-side layout
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    helpers::page_header(ui, title, subtitle);
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if helpers::secondary_button(ui, "Export JSON", !disabled).clicked() {
                        self.show_export_panel = !self.show_export_panel;
                        if self.show_export_panel {
                            // Don't reset export state when opening panel
                        }
                    }

                    ui.add_space(8.0);

                    let button_label = if loading {
                        "Inspecting..."
                    } else if matches!(&self.inspection, InspectionState::Idle) {
                        "Run inspection"
                    } else {
                        "Refresh inspection"
                    };

                    if helpers::primary_button(ui, button_label, !disabled).clicked() {
                        self.start_inspection();
                    }
                });
            });
        }

        // Export panel (shown inline when open)
        if self.show_export_panel {
            ui.add_space(16.0);
            self.show_export_panel(ui, snapshot);
        }
    }

    fn show_summary_cards(
        &mut self,
        ui: &mut egui::Ui,
        result: &super::inspection::CapturedInspection,
    ) {
        let colors = ThemeColors::from_style(ui.style());
        let snapshot = &result.snapshot;

        // Get status from snapshot.status (not detection method)
        let (status_text, status_color) = match &snapshot.status {
            InspectionStatus::Complete => ("Complete", colors.success),
            InspectionStatus::Partial { reason } => (reason.as_str(), colors.accent),
            InspectionStatus::Failed { error } => (error.as_str(), colors.accent),
        };

        // Use CapturedInspection.error_count for total recorded errors
        let error_count = result.error_count;

        // Use HKLM FolderTypes count for System folder types (not HKCU + HKLM)
        let system_folder_count = snapshot.hklm_folder_types.types.len();

        let available = ui.available_width();
        let card_width = (available - 2.0 * CARD_GAP) / 3.0;

        if card_width >= 150.0 {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = CARD_GAP;

                helpers::metric_card(
                    ui,
                    card_width,
                    "Inspection status",
                    status_text,
                    status_color,
                    20.0,
                );

                helpers::metric_card(
                    ui,
                    card_width,
                    "Recorded errors",
                    &error_count.to_string(),
                    colors.text,
                    28.0,
                );

                helpers::metric_card(
                    ui,
                    card_width,
                    "System folder types",
                    &system_folder_count.to_string(),
                    colors.text,
                    28.0,
                );
            });
        } else {
            // Stack cards vertically at narrow widths
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = CARD_GAP;

                helpers::metric_card(
                    ui,
                    available,
                    "Inspection status",
                    status_text,
                    status_color,
                    20.0,
                );

                helpers::metric_card(
                    ui,
                    available,
                    "Recorded errors",
                    &error_count.to_string(),
                    colors.text,
                    28.0,
                );

                helpers::metric_card(
                    ui,
                    available,
                    "System folder types",
                    &system_folder_count.to_string(),
                    colors.text,
                    28.0,
                );
            });
        }
    }

    fn show_export_panel(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &Arc<winview_core::model::InspectionSnapshot>,
    ) {
        let colors = ThemeColors::from_style(ui.style());

        helpers::section_card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Export captured snapshot");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        self.show_export_panel = false;
                    }
                });
            });

            ui.add_space(8.0);

            ui.label(
                egui::RichText::new(
                    "Exports contain the complete captured snapshot, including raw values and recorded diagnostics."
                )
                .size(12.0)
                .color(colors.secondary),
            );

            ui.add_space(4.0);

            ui.label(
                egui::RichText::new(
                    "Snapshots may contain personal paths and system-specific information.",
                )
                .size(12.0)
                .color(colors.secondary),
            );

            ui.add_space(8.0);

            let running = self.export_browser.is_running();
            ui.add_enabled(
                !running,
                egui::TextEdit::singleline(self.export_browser.destination_mut())
                    .desired_width(f32::INFINITY)
                    .hint_text("C:\\Users\\YourName\\Documents\\winview-snapshot.json"),
            );

            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                if helpers::primary_button(ui, "Export JSON", !running).clicked() {
                    self.export_browser.start(Arc::clone(snapshot));
                }

                if running {
                    ui.spinner();
                    ui.label("Exporting captured snapshot...");
                }
            });

            ui.add_space(8.0);

            ui.small(
                egui::RichText::new("Existing files will not be overwritten.")
                    .color(colors.secondary),
            );
            ui.small(
                egui::RichText::new("The exported snapshot is not a restorable registry backup.")
                    .color(colors.secondary),
            );
            ui.small(
                egui::RichText::new("Keep the application open until the export completes.")
                    .color(colors.secondary),
            );
            ui.small(
                egui::RichText::new("A failed or interrupted write may leave an incomplete new file. Export is not atomic.")
                    .color(colors.secondary),
            );

            if let Some(result) = self.export_browser.result() {
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);
                match result {
                    Ok(path) => {
                        ui.label(
                            egui::RichText::new(format!("Export complete: {}", path.display()))
                                .color(colors.success)
                                .strong(),
                        );
                    }
                    Err(error) => {
                        ui.label(
                            egui::RichText::new(format!("Export failed: {}", error))
                                .color(colors.accent)
                                .strong(),
                        );
                    }
                }
            }
        });
    }

    fn start_inspection(&mut self) {
        let _ = self.inspection.start(|| {
            let reader = winview_registry::WindowsRegistryReader;
            reader.inspect_all().map_err(|error| error.to_string())
        });

        self.folder_browser = FolderBrowser::default();
        self.registry_browser = RegistryBrowser::default();
        self.advanced_browser = AdvancedBrowser::default();
        self.global_error_pager = ErrorPager::default();
        // Don't reset export state - preserve progress/results
        self.show_export_panel = false;
        self.page = InspectorPage::Overview;
    }
}
