// winview-app/src/gui/overview.rs

use std::collections::BTreeMap;

use eframe::egui;

use winview_core::inspection::{count_folder_types_read_errors, count_key_read_errors};

use winview_core::model::{DetectionMethod, InspectionSnapshot, KeySnapshot, SnapshotMetadata};

use super::style::{helpers, ThemeColors};

#[derive(Clone)]
pub(super) struct DomainOverview {
    pub(super) name: &'static str,
    pub(super) count: usize,
    pub(super) unit: &'static str,
    pub(super) errors: usize,
}

#[derive(Clone)]
pub(super) struct InspectionOverview {
    pub(super) metadata: [(&'static str, String); 5],

    pub(super) domains: [DomainOverview; 7],

    pub(super) global_errors: usize,
}

fn optional_text(value: Option<&str>) -> String {
    value
        .filter(|text| !text.trim().is_empty())
        .unwrap_or("Unavailable")
        .to_string()
}

fn optional_number(value: Option<u32>) -> String {
    value
        .map(|number| number.to_string())
        .unwrap_or_else(|| "Unavailable".into())
}

fn metadata_rows(metadata: &SnapshotMetadata) -> [(&'static str, String); 5] {
    let method = match metadata.detection_method {
        DetectionMethod::RtlGetVersion => "RtlGetVersion",
        DetectionMethod::RegistryFallback => "Registry fallback",
        DetectionMethod::Failed => "Detection failed",
    };

    [
        (
            "Registry product name",
            optional_text(metadata.windows_product_name.as_deref()),
        ),
        ("Windows build", optional_number(metadata.windows_build)),
        ("Windows UBR", optional_number(metadata.windows_ubr)),
        ("Detection method", method.to_string()),
        ("Captured at", optional_text(Some(&metadata.captured_at))),
    ]
}

fn recursive_domain(name: &'static str, keys: &BTreeMap<String, KeySnapshot>) -> DomainOverview {
    DomainOverview {
        name,
        count: keys.len(),
        unit: "root records",
        errors: keys.values().map(count_key_read_errors).sum(),
    }
}

impl InspectionOverview {
    pub(super) fn from_snapshot(snapshot: &InspectionSnapshot) -> Self {
        Self {
            metadata: metadata_rows(&snapshot.metadata),

            domains: [
                DomainOverview {
                    name: "HKCU FolderTypes",
                    count: snapshot.hkcu_folder_types.types.len(),
                    unit: "folder types",
                    errors: count_folder_types_read_errors(&snapshot.hkcu_folder_types),
                },
                DomainOverview {
                    name: "HKLM FolderTypes",
                    count: snapshot.hklm_folder_types.types.len(),
                    unit: "folder types",
                    errors: count_folder_types_read_errors(&snapshot.hklm_folder_types),
                },
                recursive_domain("Bags", &snapshot.bags),
                recursive_domain("Streams", &snapshot.streams),
                DomainOverview {
                    name: "Advanced",
                    count: snapshot.advanced.values.len(),
                    unit: "value records",
                    errors: count_key_read_errors(&snapshot.advanced),
                },
                recursive_domain("CLSID", &snapshot.clsid),
                recursive_domain("Policies", &snapshot.policies),
            ],

            global_errors: snapshot.errors.len(),
        }
    }
}

/// Windows family classification for presentation only.
/// Does not modify captured metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowsFamily {
    Windows11,
    Windows10,
    WindowsServer,
    Unknown,
}

/// Recognized Windows 11 client builds for conservative classification.
const WINDOWS_11_CLIENT_BUILDS: &[u32] = &[22000, 22621, 22631, 26100, 26200];

/// Determines the Windows family for display purposes only.
/// Returns the raw product name unchanged when uncertain.
fn infer_windows_family(
    build: Option<u32>,
    product_name: Option<&str>,
) -> (WindowsFamily, Option<&'static str>) {
    let Some(build) = build else {
        return (WindowsFamily::Unknown, None);
    };

    let is_windows_11_build = WINDOWS_11_CLIENT_BUILDS.contains(&build);

    let product_lower = product_name.map(|s| s.to_lowercase());
    let is_server = product_lower
        .as_deref()
        .is_some_and(|s| s.contains("server"));
    let is_windows_10 = product_lower
        .as_deref()
        .is_some_and(|s| s.contains("windows 10"));
    let is_windows_11_product = product_lower
        .as_deref()
        .is_some_and(|s| s.contains("windows 11"));

    // Conservative classification: only recognize known client builds
    if is_windows_11_build && !is_server {
        (WindowsFamily::Windows11, Some("Windows 11"))
    } else if is_windows_10 && !is_server {
        (WindowsFamily::Windows10, Some("Windows 10"))
    } else if is_server {
        (WindowsFamily::WindowsServer, Some("Windows Server"))
    } else if is_windows_11_product && !is_server {
        // Product name says Windows 11 but build not in known list - uncertain
        (WindowsFamily::Unknown, None)
    } else {
        (WindowsFamily::Unknown, None)
    }
}

/// Show the overview page content (without summary cards - those are in app.rs).
/// Accepts the full CapturedInspection to access snapshot.status and error_count.
pub(super) fn show_overview(
    ui: &mut egui::Ui,
    overview: &InspectionOverview,
    _result: &super::inspection::CapturedInspection,
) {
    let colors = ThemeColors::from_style(ui.style());

    // Windows information section - wrapped in section_card
    helpers::section_card(ui, |ui| {
        // Windows family inference (conservative, no green badge)
        let build = overview.metadata[1].1.parse::<u32>().ok();
        let product_name = if overview.metadata[0].1 != "Unavailable" {
            Some(overview.metadata[0].1.as_str())
        } else {
            None
        };
        let (family, family_label) = infer_windows_family(build, product_name);

        if let Some(label) = family_label {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Windows family:")
                        .size(13.0)
                        .color(colors.secondary),
                );
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(label)
                        .size(13.0)
                        .strong()
                        .color(colors.text),
                );
                // No status badge - just show the inferred family name
                if family == WindowsFamily::Windows11
                    && product_name.is_some_and(|p| p.to_lowercase().contains("windows 10"))
                {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("(Registry product name differs)")
                            .size(12.0)
                            .italics()
                            .color(colors.secondary),
                    );
                }
            });
            ui.add_space(8.0);
        }

        // Metadata table - two column layout
        egui::Grid::new("inspection_metadata")
            .num_columns(2)
            .striped(false)
            .min_col_width(180.0)
            .show(ui, |ui| {
                for (label, value) in &overview.metadata {
                    // Combine build and UBR for display
                    let display_value = if label == &"Windows build" {
                        let build = overview.metadata[1].1.as_str();
                        let ubr = overview.metadata[2].1.as_str();
                        if build != "Unavailable" && ubr != "Unavailable" && ubr != "0" {
                            format!("{}.{}", build, ubr)
                        } else {
                            build.to_string()
                        }
                    } else {
                        value.clone()
                    };

                    ui.label(
                        egui::RichText::new(*label)
                            .size(13.0)
                            .color(colors.secondary),
                    );
                    ui.label(
                        egui::RichText::new(display_value)
                            .size(13.0)
                            .color(colors.text),
                    );
                    ui.end_row();
                }
            });
    });

    ui.add_space(14.0);

    // Inspection domains section - wrapped in section_card
    helpers::section_card(ui, |ui| {
        // Table with columns: Domain (~62%), Captured (~25%), Errors (~13%)
        egui::Grid::new("inspection_domains")
            .num_columns(3)
            .striped(false)
            .min_col_width(120.0)
            .show(ui, |ui| {
                // Header row
                ui.label(
                    egui::RichText::new("Domain")
                        .size(13.0)
                        .strong()
                        .color(colors.text),
                );
                ui.label(
                    egui::RichText::new("Captured")
                        .size(13.0)
                        .strong()
                        .color(colors.text),
                );
                ui.label(
                    egui::RichText::new("Errors")
                        .size(13.0)
                        .strong()
                        .color(colors.text),
                );
                ui.end_row();

                for (idx, domain) in overview.domains.iter().enumerate() {
                    // Row divider
                    if idx > 0 {
                        ui.painter().line_segment(
                            [
                                egui::pos2(ui.min_rect().left(), ui.cursor().top() - 4.0),
                                egui::pos2(ui.max_rect().right(), ui.cursor().top() - 4.0),
                            ],
                            egui::Stroke::new(1.0, colors.border),
                        );
                    }

                    ui.label(
                        egui::RichText::new(domain.name)
                            .size(13.0)
                            .color(colors.text),
                    );
                    ui.label(
                        egui::RichText::new(format!("{} {}", domain.count, domain.unit))
                            .size(13.0)
                            .color(colors.text),
                    );
                    let error_color = if domain.errors > 0 {
                        colors.accent
                    } else {
                        colors.success
                    };
                    ui.label(
                        egui::RichText::new(domain.errors.to_string())
                            .size(13.0)
                            .color(error_color)
                            .strong(),
                    );
                    ui.end_row();
                }
            });

        ui.add_space(8.0);

        // Global errors summary
        let error_kind = if overview.global_errors > 0 {
            colors.accent
        } else {
            colors.success
        };
        ui.label(
            egui::RichText::new(format!(
                "Global inspection errors: {}",
                overview.global_errors
            ))
            .size(12.0)
            .color(error_kind)
            .strong(),
        );

        ui.add_space(8.0);

        ui.small(
            egui::RichText::new(
                "Counts describe captured snapshot records. \
                 They may include failed reads, overlapping \
                 registry roots, or incomplete data.",
            )
            .color(colors.secondary),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    use winview_core::inspection::count_snapshot_read_errors;

    use winview_core::model::{FolderTypeSnapshot, InspectionError, ReadError, ValueReadResult};

    use winview_core::RootKey;

    fn error(path: &str) -> InspectionError {
        InspectionError {
            key_path: path.into(),
            root: RootKey::Hkcu,
            operation: "get_value".into(),
            error: "injected failure".into(),
        }
    }

    #[test]
    fn overview_formats_recorded_metadata() {
        let metadata = SnapshotMetadata {
            captured_at: "2026-01-01T12:00:00Z".into(),
            windows_build: Some(26100),
            windows_ubr: Some(9974),
            windows_product_name: Some("Synthetic Windows".into()),
            detection_method: DetectionMethod::RtlGetVersion,
        };

        let rows = metadata_rows(&metadata);

        assert_eq!(rows[0].1, "Synthetic Windows");
        assert_eq!(rows[1].1, "26100");
        assert_eq!(rows[2].1, "9974");
        assert_eq!(rows[3].1, "RtlGetVersion");
        assert_eq!(rows[4].1, "2026-01-01T12:00:00Z");
    }

    #[test]
    fn overview_handles_missing_metadata() {
        let mut metadata = SnapshotMetadata::default();

        let rows = metadata_rows(&metadata);

        assert_eq!(rows[0].1, "Unavailable");
        assert_eq!(rows[1].1, "Unavailable");
        assert_eq!(rows[2].1, "Unavailable");
        assert_eq!(rows[3].1, "Detection failed");
        assert_eq!(rows[4].1, "Unavailable");

        metadata.detection_method = DetectionMethod::RegistryFallback;
        metadata.windows_product_name = Some("   ".into());

        let rows = metadata_rows(&metadata);

        assert_eq!(rows[0].1, "Unavailable");
        assert_eq!(rows[3].1, "Registry fallback");
    }

    #[test]
    fn overview_counts_all_domains_and_nested_errors() {
        let mut snapshot = InspectionSnapshot::default();

        snapshot.errors.push(error("global"));

        for folder_types in [
            &mut snapshot.hkcu_folder_types,
            &mut snapshot.hklm_folder_types,
        ] {
            folder_types.read_errors.push(error("FolderTypes"));

            let mut folder = FolderTypeSnapshot::default();
            folder.read_errors.push(error("FolderTypes\\GUID"));
            folder_types.types.insert("GUID".into(), folder);
        }

        for domain in [
            &mut snapshot.bags,
            &mut snapshot.streams,
            &mut snapshot.clsid,
            &mut snapshot.policies,
        ] {
            let mut root = KeySnapshot::default();
            root.read_errors.push(error("root"));

            let mut child = KeySnapshot::default();
            child.read_errors.push(error("root\\child"));

            root.subkeys.insert("child".into(), child);
            domain.insert("root".into(), root);
        }

        snapshot.advanced.values.insert(
            "Missing".into(),
            ValueReadResult::Failure(ReadError::ValueNotFound {
                name: "Missing".into(),
            }),
        );

        snapshot.advanced.read_errors.push(error("Advanced"));

        let overview = InspectionOverview::from_snapshot(&snapshot);

        let names: Vec<_> = overview.domains.iter().map(|domain| domain.name).collect();

        assert_eq!(
            names,
            vec![
                "HKCU FolderTypes",
                "HKLM FolderTypes",
                "Bags",
                "Streams",
                "Advanced",
                "CLSID",
                "Policies",
            ]
        );

        for domain in &overview.domains {
            assert_eq!(domain.count, 1);
        }

        let counts: Vec<_> = overview
            .domains
            .iter()
            .map(|domain| domain.errors)
            .collect();

        assert_eq!(counts, vec![2, 2, 2, 2, 1, 2, 2]);

        assert_eq!(overview.global_errors, 1);

        let total = overview.global_errors
            + overview
                .domains
                .iter()
                .map(|domain| domain.errors)
                .sum::<usize>();

        assert_eq!(total, 14);

        assert_eq!(total, count_snapshot_read_errors(&snapshot));

        assert!(!winview_core::inspection::snapshot_has_successful_observations(&snapshot));
    }

    #[test]
    fn overview_distinguishes_empty_and_captured_data() {
        let mut snapshot = InspectionSnapshot::default();

        let overview = InspectionOverview::from_snapshot(&snapshot);

        assert!(!winview_core::inspection::snapshot_has_successful_observations(&snapshot));
        assert_eq!(overview.global_errors, 0);
        assert!(overview
            .domains
            .iter()
            .all(|domain| { domain.count == 0 && domain.errors == 0 }));

        snapshot.hkcu_folder_types.types.insert(
            "GUID".into(),
            FolderTypeSnapshot {
                guid: "GUID".into(),
                canonical_name: Some("Documents".into()),
                ..Default::default()
            },
        );

        let overview = InspectionOverview::from_snapshot(&snapshot);

        assert!(winview_core::inspection::snapshot_has_successful_observations(&snapshot));
        assert_eq!(overview.domains[0].count, 1);
    }

    #[test]
    fn infer_windows_family_recognizes_windows_11_builds() {
        let (family, label) = infer_windows_family(Some(22000), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows11);
        assert_eq!(label, Some("Windows 11"));

        let (family, label) = infer_windows_family(Some(22621), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows11);
        assert_eq!(label, Some("Windows 11"));

        let (family, label) = infer_windows_family(Some(22631), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows11);
        assert_eq!(label, Some("Windows 11"));

        let (family, label) = infer_windows_family(Some(26100), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows11);
        assert_eq!(label, Some("Windows 11"));

        let (family, label) = infer_windows_family(Some(26200), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows11);
        assert_eq!(label, Some("Windows 11"));
    }

    #[test]
    fn infer_windows_family_recognizes_windows_10() {
        let (family, label) = infer_windows_family(Some(19045), Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Windows10);
        assert_eq!(label, Some("Windows 10"));
    }

    #[test]
    fn infer_windows_family_recognizes_server() {
        let (family, label) = infer_windows_family(Some(20348), Some("Windows Server 2022"));
        assert_eq!(family, WindowsFamily::WindowsServer);
        assert_eq!(label, Some("Windows Server"));

        let (family, label) = infer_windows_family(Some(26100), Some("Windows Server 2025"));
        assert_eq!(family, WindowsFamily::WindowsServer);
        assert_eq!(label, Some("Windows Server"));
    }

    #[test]
    fn infer_windows_family_uncertain_returns_unknown() {
        // High build not in known list
        let (family, label) = infer_windows_family(Some(30000), Some("Windows 11 Enterprise"));
        assert_eq!(family, WindowsFamily::Unknown);
        assert_eq!(label, None);

        // Missing build
        let (family, label) = infer_windows_family(None, Some("Windows 10 Pro"));
        assert_eq!(family, WindowsFamily::Unknown);
        assert_eq!(label, None);
    }

    #[test]
    fn infer_windows_family_does_not_misclassify_server() {
        // Server build not in client list
        let (family, label) = infer_windows_family(Some(22621), Some("Windows Server 2022"));
        assert_eq!(family, WindowsFamily::WindowsServer);
        assert_eq!(label, Some("Windows Server"));
    }
}
