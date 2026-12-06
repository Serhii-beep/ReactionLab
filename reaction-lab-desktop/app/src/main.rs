#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about_sheet_view;
mod answer_failure;
mod answer_fetch;
mod answer_topic;
mod app_about_sheet_view;
mod app_directories;
mod app_event;
mod app_icon;
mod arrowhead_direction;
mod atom_balls;
mod badge_tone;
mod badge_view;
mod bench_bar_view;
mod bench_change;
mod bench_prediction;
mod bench_units;
mod bond_type;
mod border_dash;
mod builder_hud_view;
mod builder_overlay;
mod builder_overlay_view;
mod builder_status;
mod builder_status_tone;
mod builder_target;
mod button_variant;
mod buttons;
mod cache_directives;
mod cache_entry;
mod cached_answer_file;
mod catalog;
mod catalog_cache;
mod catalog_client;
mod catalog_documents;
mod catalog_event;
mod catalog_job;
mod catalog_manifest;
mod catalog_match;
mod catalog_outcome;
mod catalog_reply;
mod catalog_worker;
mod charge_badge;
mod chart_emphasis;
mod chart_series;
mod chart_tick;
mod chem_equation_view;
mod chem_formula_view;
mod command_bar_view;
mod conditions_analysis;
mod conditions_curve;
mod conditions_entries;
mod conditions_fix;
mod conditions_fix_kind;
mod conditions_format;
mod conditions_participant_entry;
mod conditions_reaction_entry;
mod conditions_request;
mod conditions_result;
mod conditions_sheet_view;
mod conditions_verdict;
mod constitution;
mod control_size;
mod crystal_lattice;
mod crystal_structure;
mod cursor_page;
mod dashed_outline_view;
mod decimal_format;
mod desktop_app;
mod diagram_progress;
mod effect_preset;
mod element_category;
mod element_detail_view;
mod element_entry;
mod element_summary;
mod element_tile_view;
mod empty_state_view;
mod energy_diagram_labels;
mod energy_diagram_layout;
mod energy_diagram_paths;
mod energy_diagram_view;
mod energy_profile;
mod energy_scale;
mod energy_tone;
mod energy_verdict;
mod engine;
mod engine_command;
mod engine_library;
mod engine_operation;
mod engine_reply;
mod engine_state;
mod engine_topic;
mod engine_worker;
mod equation_term;
mod equilibrium_lean;
mod equilibrium_panel_view;
mod fetch_attempt;
mod fetch_policy;
mod focus_request;
mod focused_conditions;
mod form_encoding;
mod frame_clock;
mod frame_stats;
mod gas_plans;
mod geometry_atom;
mod graphics_backend;
mod grid_step;
mod heavy_atom_graph;
mod hill_formula;
mod hill_term;
mod hole_set;
mod hovered_unit;
mod hud_placement;
mod ion_count;
mod ion_geometry;
mod ion_role;
mod ion_species;
mod ionic_formula;
mod iso_timestamp;
mod kbd_view;
mod keyed_selection;
mod lab;
mod lab_conditions;
mod lab_frame;
mod lab_message;
mod lab_settings;
mod lab_states;
mod lab_view;
mod lab_window;
mod label_placement;
mod language;
mod lattice_ion;
mod lattice_sites;
mod listing_kind;
mod match_query;
mod matter_state;
mod menus_view;
mod message_argument;
mod message_table;
mod messages;
mod mirror_plane_description;
mod missing_reactant;
mod molecular_structure;
mod molecule_builder;
mod molecule_identity;
mod molecule_sketch;
mod object_hud_view;
mod palette_choice;
mod palette_option;
mod palette_view;
mod participant_role;
mod pending_fetch;
mod periodic_cell;
mod periodic_table_view;
mod placed_point_group;
mod placed_sketch;
mod point_group_description;
#[cfg(target_os = "linux")]
mod portal_theme;
mod precipitates;
mod predicted_participant;
mod predicted_reaction;
mod predicted_reaction_view;
mod predicted_reactions_view;
mod prediction_request;
mod prediction_result;
mod pressure_hint;
mod rate_panel_view;
mod reactant_consumption;
mod reaction_conditions;
mod reaction_energetics_of;
mod reaction_equilibrium;
mod reaction_kinetics;
mod reaction_matches;
mod reaction_outcome;
mod reaction_participant;
mod reaction_phase;
mod reaction_phase_name;
mod reaction_run;
mod reaction_script_builder;
mod reaction_summary;
mod reaction_timeline;
mod reactions_sheet_view;
mod readiness;
mod release_feed_source;
mod ring_layout;
mod ring_placement;
mod rotation_axis_description;
mod rounded_rect_path;
mod run_command;
mod run_event;
mod run_scrubber_view;
mod run_status;
mod run_step;
mod run_steps_view;
mod run_transport_view;
mod saved_molecule;
mod saved_outcome;
mod scene_request;
mod scored_reaction;
mod search_key;
mod segmented_view;
mod select_action;
mod select_menu;
mod select_popup;
mod select_view;
mod selected_atom_summary;
mod sheet_view;
mod shell_colors;
mod shell_style;
mod sketch_alignment;
mod sketch_analysis;
mod sketch_atom;
mod sketch_atom_description;
mod sketch_atom_entry;
mod sketch_bond;
mod sketch_description;
mod sketch_editor;
mod sketch_geometry;
mod sketch_request;
mod sketch_revision;
mod sketch_selection;
mod sketch_units;
mod slider_setting;
mod slider_view;
mod solid_colors;
mod species_amount;
mod spinner_view;
mod standard_state;
mod structure_atom;
mod structure_bond;
mod structure_key_result;
mod substance_detail;
mod substance_kind;
mod substance_listing;
mod substance_summary;
mod system_clipboard;
mod system_settings;
mod temperature_chart;
mod temperature_chart_view;
mod theme_choice;
mod third_party_notices;
mod toast;
mod toast_accent;
mod toast_action;
mod toast_tone;
mod toast_view;
mod toasts;
mod ui_overlay;
mod undo_history;
mod update_check_kind;
mod update_command;
mod update_locator;
mod update_offer;
mod update_reply;
mod update_state;
mod update_support;
mod update_worker;
mod updates;
mod user_molecules;
mod valence_status;
mod verdict_batch;
mod verdict_request;
mod water_calorimetry;
mod water_reading;
mod water_thermometer_view;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_settings;
mod workspace;
mod workspace_item;

use std::error::Error;
use std::process::ExitCode;

use app_event::AppEvent;
use desktop_app::DesktopApp;
use update_locator::UpdateLocator;
use velopack::VelopackApp;
use winit::event_loop::EventLoop;

fn main() -> ExitCode {
    let mut velopack = VelopackApp::build();

    if let Some(locator) = UpdateLocator::config() {
        velopack = velopack.set_locator(locator);
    }

    velopack.run();

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut cause = Some(error.as_ref());

            while let Some(current) = cause {
                eprintln!("{current}");
                cause = current.source();
            }

            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::<AppEvent>::with_user_event().build()?;
    let mut desktop_app = DesktopApp::new(event_loop.create_proxy());

    event_loop.run_app(&mut desktop_app)?;

    desktop_app.into_result()
}
