use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::style_helpers::{auto, fr, length, minmax};
use reaction_lab_ui::taffy::{AlignItems, JustifyContent, TrackSizingFunction};
use reaction_lab_ui::{Border, CornerRadii, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, TextBlock};

use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::chem_formula_view::ChemFormulaView;
use crate::control_size::ControlSize;
use crate::decimal_format::DecimalFormat;
use crate::element_tile_view::ElementTileView;
use crate::empty_state_view::EmptyStateView;
use crate::hill_formula::HillFormula;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::substance_detail::SubstanceDetail;

pub(crate) struct AboutSheetView;

impl AboutSheetView {
    const SKELETON_ROWS: usize = 4;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("about")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let substance_id = lab.about_substance_id.clone().unwrap_or_default();
        let detail = lab.catalog.detail(&substance_id);
        let label = match detail {
            Some(detail) => lab.format("lab.about.label", &[("name", detail.name.clone().into())]),
            None => lab.text("lab.about.labelPending"),
        };
        let titles = match detail {
            Some(detail) => Element::container()
                .column()
                .gap(DesignTokens::SPACE_0_5)
                .min_width_zero()
                .shrink(1.0)
                .child(ChemFormulaView::build(
                    style,
                    &detail.formula,
                    0,
                    detail.state_at_room_temperature,
                    style.sans(DesignTokens::TEXT_2XL, 1.25).weight(600),
                ))
                .child(Element::text(TextBlock::plain(detail.name.clone(), style.sans(DesignTokens::TEXT_LG, 1.5))))
                .maybe(detail.iupac_name.clone().map(|iupac| {
                    Element::text(TextBlock::plain(
                        iupac,
                        style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
                    ))
                })),
            None => Element::container()
                .width(160.0)
                .height(DesignTokens::TEXT_2XL)
                .background(colors.surface_hover)
                .radius(DesignTokens::RADIUS_SM),
        };
        let head = Element::container()
            .row()
            .align_items(AlignItems::FLEX_START)
            .justify(JustifyContent::SPACE_BETWEEN)
            .gap(DesignTokens::SPACE_3)
            .padding_sides(DesignTokens::SPACE_5, DesignTokens::SPACE_5, DesignTokens::SPACE_3, DesignTokens::SPACE_5)
            .child(titles)
            .child(
                Buttons::icon(
                    style,
                    Self::key().child("close"),
                    ControlSize::Small,
                    IconName::X,
                    &lab.text("lab.about.close"),
                    LabMessage::CloseAbout,
                )
                .autofocus(),
            );
        let body = match detail {
            Some(detail) => Self::sections(style, lab, detail),
            None if lab.catalog.detail_failed(&substance_id) => vec![EmptyStateView::build(
                style,
                IconName::TriangleAlert,
                true,
                &lab.text("lab.about.failed"),
                Some(&lab.text("lab.about.failedDetail")),
                vec![Buttons::text(
                    style,
                    Self::key().child("retry"),
                    ButtonVariant::Primary,
                    ControlSize::Medium,
                    &lab.text("lab.about.retry"),
                    None,
                    LabMessage::RetryAbout,
                )],
            )],
            None => vec![Element::container().column().gap(DesignTokens::SPACE_2).children(
                (0..Self::SKELETON_ROWS).map(|_| {
                    Element::container()
                        .height(style.control_height(ControlSize::Small))
                        .background(colors.surface_hover)
                        .radius(DesignTokens::RADIUS_SM)
                }),
            )],
        };
        let panel = Element::container()
            .key(Self::key())
            .column()
            .width(DesignTokens::SHEET_INLINE_SIZE)
            .max_width_percent(1.0)
            .fill_height()
            .paint(
                Paint::default()
                    .background(colors.surface_panel)
                    .shadows(&style.elevation(4))
                    .radii(CornerRadii::all(0.0)),
            )
            .clip()
            .color(colors.text_primary)
            .role(Role::Dialog)
            .label(label)
            .on_dismiss(LabMessage::CloseAbout)
            .child(head)
            .child(
                Element::container()
                    .column()
                    .gap(DesignTokens::SPACE_5)
                    .padding_sides(0.0, DesignTokens::SPACE_5, DesignTokens::SPACE_5, DesignTokens::SPACE_5)
                    .grow(1.0)
                    .min_height_zero()
                    .key(Self::key().child("body"))
                    .scroll_vertically()
                    .scroll_gutter(ShellStyle::SCROLLBAR_GUTTER)
                    .children(body),
            );

        Element::container().cover().row().justify(JustifyContent::FLEX_END).child(panel)
    }

    fn sections(style: &ShellStyle, lab: &Lab, detail: &SubstanceDetail) -> Vec<Element<LabMessage>> {
        let colors = &style.colors;
        let language = lab.language();
        let mut properties: Vec<(String, String)> = Vec::new();

        if let Some(mass) = detail.weight_grams_per_mole {
            properties.push((
                lab.text("lab.about.molarMass"),
                lab.format("lab.about.gramsPerMole", &[("mass", DecimalFormat::format(mass, 0, 3, language).into())]),
            ));
        }

        properties.push((
            lab.text("lab.about.state"),
            lab.text(&format!(
                "lab.about.states.{}",
                detail.state_at_room_temperature.map_or("Unknown", |state| state.key())
            )),
        ));

        let kind = lab.text(&format!("lab.about.kinds.{}", detail.kind.key()));

        properties.push((
            lab.text("lab.about.kind"),
            if detail.is_organic { format!("{kind} {}", lab.text("lab.about.organic")) } else { kind },
        ));

        if let Some(category) = &detail.category {
            properties.push((lab.text("lab.about.category"), Self::readable_category(category)));
        }

        if let Some(structure) = &detail.structure {
            properties.push((
                lab.text("lab.about.size"),
                lab.format(
                    "lab.about.atomsAndBonds",
                    &[("atoms", structure.atoms.len().into()), ("bonds", structure.bonds.len().into())],
                ),
            ));
        }

        let columns: Vec<TrackSizingFunction> = vec![auto(), minmax(length(0.0), fr(1.0))];
        let mut list =
            Element::container().grid(columns, Vec::new()).gaps(DesignTokens::SPACE_1_5, DesignTokens::SPACE_4);

        for (term, value) in properties {
            list = list
                .child(Element::text(TextBlock::plain(
                    term,
                    style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_tertiary),
                )))
                .child(Element::text(TextBlock::plain(value, style.mono(DesignTokens::TEXT_SM, 1.5).tabular())));
        }

        let mut sections = vec![Self::section(style, &lab.text("lab.about.properties"), list)];
        let constituents: Vec<Element<LabMessage>> = HillFormula::terms(&detail.hill_formula)
            .into_iter()
            .filter_map(|term| {
                let element = lab.catalog.element(&term.symbol)?;

                Some(
                    Element::container()
                        .row()
                        .center_items()
                        .gap(DesignTokens::SPACE_1_5)
                        .padding_axes(DesignTokens::SPACE_1, DesignTokens::SPACE_3)
                        .border_width(1.0, 1.0, 1.0, 1.0)
                        .paint(
                            Paint::default()
                                .background(colors.surface_raised)
                                .border(Border::all(1.0, colors.border_default))
                                .radius(DesignTokens::RADIUS_FULL),
                        )
                        .role(Role::ListItem)
                        .child(ElementTileView::small(style, &element.symbol, element.category))
                        .child(Element::text(
                            TextBlock::plain(element.name.clone(), style.sans(DesignTokens::TEXT_XS, 1.25))
                                .single_line(),
                        ))
                        .child(Element::text(
                            TextBlock::plain(
                                format!("\u{d7}{}", term.count),
                                style.mono(DesignTokens::TEXT_XS, 1.25).color(colors.text_tertiary),
                            )
                            .single_line(),
                        )),
                )
            })
            .collect();

        if !constituents.is_empty() {
            sections.push(Self::section(
                style,
                &lab.text("lab.about.madeOf"),
                Element::container()
                    .row()
                    .wrapping()
                    .gap(DesignTokens::SPACE_2)
                    .role(Role::List)
                    .children(constituents),
            ));
        }

        if let Some(safety) = &detail.safety_information {
            sections.push(
                Element::container()
                    .row()
                    .gap(DesignTokens::SPACE_2)
                    .padding(DesignTokens::SPACE_3)
                    .background(colors.surface_base)
                    .radius(DesignTokens::RADIUS_MD)
                    .child(
                        Element::container().absolute().inset(Some(0.0), None, Some(0.0), Some(0.0)).width(3.0).paint(
                            Paint::default().background(colors.warning).radii(CornerRadii {
                                top_left: DesignTokens::RADIUS_MD,
                                top_right: 0.0,
                                bottom_right: 0.0,
                                bottom_left: DesignTokens::RADIUS_MD,
                            }),
                        ),
                    )
                    .child(
                        Element::icon(IconMark::new(IconName::TriangleAlert, 14.0).color(colors.warning))
                            .label(lab.text("lab.about.safety")),
                    )
                    .child(
                        Element::text(TextBlock::plain(safety.clone(), style.sans(DesignTokens::TEXT_SM, 1.5)))
                            .shrink(1.0),
                    ),
            );
        }

        if let Some(description) = &detail.description {
            sections.push(Self::section(style, &lab.text("lab.about.description"), Self::prose(style, description)));
        }

        if !detail.common_names.is_empty() {
            sections.push(Self::section(
                style,
                &lab.text("lab.about.alsoKnownAs"),
                Self::prose(style, &detail.common_names.join(" \u{b7} ")),
            ));
        }

        if !detail.uses.is_empty() {
            sections.push(Self::section(style, &lab.text("lab.about.uses"), Self::list(style, &detail.uses)));
        }

        if !detail.interesting_facts.is_empty() {
            sections.push(Self::section(
                style,
                &lab.text("lab.about.didYouKnow"),
                Self::list(style, &detail.interesting_facts),
            ));
        }

        if !detail.has_curated_text() {
            sections.push(
                Element::text(TextBlock::plain(
                    lab.text("lab.about.noCuratedText"),
                    style.sans(DesignTokens::TEXT_XS, 1.5).color(colors.text_tertiary),
                ))
                .padding(DesignTokens::SPACE_3)
                .background(colors.surface_base)
                .radius(DesignTokens::RADIUS_MD),
            );
        }

        sections
    }

    fn section(style: &ShellStyle, heading: &str, content: Element<LabMessage>) -> Element<LabMessage> {
        Element::container()
            .column()
            .gap(DesignTokens::SPACE_2)
            .child(
                Element::text(TextBlock::plain(
                    heading.to_uppercase(),
                    style
                        .mono(DesignTokens::TEXT_2XS, 1.5)
                        .letter_spacing(DesignTokens::TRACKING_WIDE)
                        .color(style.colors.text_tertiary),
                ))
                .role(Role::Heading),
            )
            .child(content)
    }

    fn prose(style: &ShellStyle, text: &str) -> Element<LabMessage> {
        Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_SM, 1.5).color(style.colors.text_secondary)))
    }

    fn list(style: &ShellStyle, items: &[String]) -> Element<LabMessage> {
        let text = style.sans(DesignTokens::TEXT_SM, 1.5).color(style.colors.text_secondary);

        Element::container().column().gap(DesignTokens::SPACE_1).role(Role::List).children(items.iter().map(|item| {
            Element::container()
                .row()
                .role(Role::ListItem)
                .child(
                    Element::text(TextBlock::plain("\u{2022}", text).single_line())
                        .width(DesignTokens::SPACE_4)
                        .shrink(0.0),
                )
                .child(Element::text(TextBlock::plain(item.clone(), text)).shrink(1.0))
        }))
    }

    fn readable_category(category: &str) -> String {
        let mut readable = String::new();
        let mut previous_lower = false;

        for character in category.chars() {
            if character.is_uppercase() && previous_lower {
                readable.push(' ');
            }

            previous_lower = character.is_lowercase();
            readable.push(if character == '-' { ' ' } else { character });
        }

        readable.to_lowercase()
    }
}
