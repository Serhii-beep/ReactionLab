#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about_sheet_view;
mod answer_failure;
mod answer_fetch;
mod answer_topic;
mod app_directories;
mod app_event;
mod atom_balls;
mod badge_tone;
mod badge_view;
mod bench_bar_view;
mod bench_change;
mod bench_units;
mod bond_type;
mod button_variant;
mod buttons;
mod catalog;
mod catalog_client;
mod catalog_documents;
mod catalog_event;
mod catalog_job;
mod catalog_manifest;
mod catalog_outcome;
mod catalog_reply;
mod catalog_worker;
mod chem_equation_view;
mod chem_formula_view;
mod command_bar_view;
mod control_size;
mod crystal_lattice;
mod crystal_structure;
mod cursor_page;
mod decimal_format;
mod desktop_app;
mod element_category;
mod element_detail_view;
mod element_summary;
mod element_tile_view;
mod empty_state_view;
mod equation_term;
mod fetch_attempt;
mod fetch_policy;
mod form_encoding;
mod frame_clock;
mod frame_stats;
mod geometry_atom;
mod grid_step;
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
mod kbd_view;
mod lab;
mod lab_frame;
mod lab_message;
mod lab_settings;
mod lab_view;
mod lab_window;
mod language;
mod lattice_ion;
mod lattice_sites;
mod listing_kind;
mod matter_state;
mod menus_view;
mod message_argument;
mod message_table;
mod messages;
mod missing_reactant;
mod molecular_structure;
mod object_hud_view;
mod palette_choice;
mod palette_option;
mod palette_view;
mod participant_role;
mod pending_fetch;
mod periodic_cell;
mod periodic_table_view;
#[cfg(target_os = "linux")]
mod portal_theme;
mod reaction_matches;
mod reaction_participant;
mod reaction_summary;
mod reactions_sheet_view;
mod readiness;
mod ring_layout;
mod scene_request;
mod scored_reaction;
mod search_key;
mod sheet_view;
mod shell_colors;
mod shell_style;
mod structure_atom;
mod structure_bond;
mod substance_detail;
mod substance_kind;
mod substance_listing;
mod substance_summary;
mod system_clipboard;
mod system_settings;
mod theme_choice;
mod toast;
mod toast_tone;
mod toast_view;
mod toasts;
mod ui_overlay;
mod undo_history;
#[cfg(windows)]
#[allow(unsafe_code)]
mod windows_settings;
mod workspace;
mod workspace_item;

use std::error::Error;
use std::process::ExitCode;

use app_event::AppEvent;
use desktop_app::DesktopApp;
use winit::event_loop::EventLoop;

fn main() -> ExitCode {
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
