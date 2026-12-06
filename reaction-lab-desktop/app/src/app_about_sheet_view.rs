use reaction_lab_ui::accesskit::Role;
use reaction_lab_ui::taffy::{AlignItems, AlignSelf, JustifyContent};
use reaction_lab_ui::{CornerRadii, DesignTokens, Element, ElementKey, IconMark, IconName, Paint, Rgba, TextBlock};

use crate::app_icon::AppIcon;
use crate::button_variant::ButtonVariant;
use crate::buttons::Buttons;
use crate::control_size::ControlSize;
use crate::lab::Lab;
use crate::lab_message::LabMessage;
use crate::shell_style::ShellStyle;
use crate::spinner_view::SpinnerView;
use crate::third_party_notices::ThirdPartyNotices;
use crate::update_offer::UpdateOffer;
use crate::update_state::UpdateState;
use crate::update_support::UpdateSupport;

pub(crate) struct AppAboutSheetView;

impl AppAboutSheetView {
    const ICON_SIDE: f32 = 40.0;
    const PROGRESS_HEIGHT: f32 = 4.0;
    const MINUTES_PER_HOUR: u64 = 60;

    pub(crate) fn key() -> ElementKey {
        ElementKey::named("app-about")
    }

    pub(crate) fn build(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let titles = Element::container()
            .row()
            .align_items(AlignItems::CENTER)
            .gap(DesignTokens::SPACE_3)
            .min_width_zero()
            .maybe(
                AppIcon::drawing(Self::ICON_SIDE)
                    .map(|drawing| Element::drawing(drawing).size(Self::ICON_SIDE, Self::ICON_SIDE)),
            )
            .child(
                Element::container()
                    .column()
                    .gap(DesignTokens::SPACE_0_5)
                    .min_width_zero()
                    .child(Element::text(TextBlock::plain(
                        lab.text("app.about.title"),
                        style.sans(DesignTokens::TEXT_2XL, 1.25).weight(600),
                    )))
                    .child(Element::text(TextBlock::plain(
                        lab.format("app.about.version", &[("version", env!("CARGO_PKG_VERSION").into())]),
                        style.sans(DesignTokens::TEXT_SM, 1.5).color(colors.text_secondary),
                    ))),
            );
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
                    &lab.text("app.about.close"),
                    LabMessage::CloseAppAbout,
                )
                .autofocus(),
            );
        let mut sections = vec![
            Self::section(style, &lab.text("app.about.updates"), Self::updates(style, lab)),
            Self::section(
                style,
                &lab.text("app.about.license"),
                Element::container()
                    .column()
                    .gap(DesignTokens::SPACE_2)
                    .child(Self::prose(style, &lab.text("app.about.licenseText")))
                    .child(Self::button(
                        style,
                        "source",
                        ButtonVariant::Ghost,
                        &lab.text("app.about.source"),
                        Some(IconName::ExternalLink),
                        LabMessage::OpenSourceCode,
                    )),
            ),
        ];

        if ThirdPartyNotices::path().is_some() {
            sections.push(Self::section(
                style,
                &lab.text("app.about.notices"),
                Element::container()
                    .column()
                    .gap(DesignTokens::SPACE_2)
                    .child(Self::prose(style, &lab.text("app.about.noticesText")))
                    .child(Self::button(
                        style,
                        "notices",
                        ButtonVariant::Secondary,
                        &lab.text("app.about.openNotices"),
                        Some(IconName::FileText),
                        LabMessage::OpenNotices,
                    )),
            ));
        }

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
            .label(lab.text("app.about.label"))
            .on_dismiss(LabMessage::CloseAppAbout)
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
                    .children(sections),
            );

        Element::container().cover().row().justify(JustifyContent::FLEX_END).child(panel)
    }

    fn updates(style: &ShellStyle, lab: &Lab) -> Element<LabMessage> {
        let colors = &style.colors;
        let check = || {
            Self::button(
                style,
                "check",
                ButtonVariant::Secondary,
                &lab.text("app.about.check"),
                None,
                LabMessage::CheckForUpdates,
            )
        };
        let version = |offer: &UpdateOffer| [("version", offer.version.clone().into())];
        let content = Element::container().column().gap(DesignTokens::SPACE_2);

        match (lab.updates.support(), lab.updates.state()) {
            (UpdateSupport::NotInstalled, _) => content.child(Self::status(
                style,
                IconName::Info,
                colors.text_secondary,
                &lab.text("app.about.notInstalled"),
                None,
            )),
            (UpdateSupport::Managed, _) => content.child(Self::status(
                style,
                IconName::Building2,
                colors.text_secondary,
                &lab.text("app.about.managed"),
                None,
            )),
            (UpdateSupport::Updatable, UpdateState::Idle | UpdateState::Current | UpdateState::CheckFailed)
                if lab.updates.checking_manually() =>
            {
                content.child(
                    Element::container()
                        .row()
                        .align_items(AlignItems::CENTER)
                        .gap(DesignTokens::SPACE_2)
                        .child(SpinnerView::small(style, &lab.text("app.about.checking")))
                        .child(Self::prose(style, &lab.text("app.about.checking"))),
                )
            }
            (UpdateSupport::Updatable, UpdateState::Idle) => content.child(check()),
            (UpdateSupport::Updatable, UpdateState::Current) => content
                .child(Self::status(
                    style,
                    IconName::Check,
                    colors.success,
                    &lab.text("app.about.current"),
                    Some(Self::checked(lab)),
                ))
                .child(check()),
            (UpdateSupport::Updatable, UpdateState::CheckFailed) => {
                let key = if lab.catalog.offline() { "app.about.offline" } else { "app.about.checkFailed" };

                content
                    .child(Self::status(style, IconName::TriangleAlert, colors.warning, &lab.text(key), None))
                    .child(check())
            }
            (UpdateSupport::Updatable, UpdateState::Available(offer)) => content
                .child(Self::status(
                    style,
                    IconName::Info,
                    colors.info,
                    &lab.format("app.about.available", &version(offer)),
                    Some(lab.format("app.about.size", &[("megabytes", lab.megabytes(offer.download_bytes).into())])),
                ))
                .child(Self::button(
                    style,
                    "install",
                    ButtonVariant::Primary,
                    &lab.text("app.update.install"),
                    None,
                    LabMessage::InstallUpdate,
                )),
            (UpdateSupport::Updatable, UpdateState::Downloading { offer, received_bytes }) => {
                let total = offer.download_bytes.max(*received_bytes).max(1);
                let progress = *received_bytes as f32 / total as f32;
                let label = lab.format("app.about.downloading", &version(offer));

                content
                    .child(Self::status(style, IconName::Info, colors.info, &label, None))
                    .child(
                        Element::container()
                            .key(Self::key().child("progress"))
                            .height(Self::PROGRESS_HEIGHT)
                            .radius(DesignTokens::RADIUS_FULL)
                            .background(colors.border_default)
                            .clip()
                            .role(Role::ProgressIndicator)
                            .label(label.clone())
                            .numeric(f64::from(progress) * 100.0, 0.0, 100.0, 1.0)
                            .child(
                                Element::container()
                                    .width_percent(progress)
                                    .fill_height()
                                    .radius(DesignTokens::RADIUS_FULL)
                                    .background(colors.info),
                            ),
                    )
                    .child(Self::note(
                        style,
                        &lab.format(
                            "app.update.downloadingDetail",
                            &[
                                ("received", lab.megabytes(*received_bytes).into()),
                                ("total", lab.megabytes(total).into()),
                            ],
                        ),
                    ))
            }
            (UpdateSupport::Updatable, UpdateState::DownloadFailed(_)) => content
                .child(Self::status(
                    style,
                    IconName::TriangleAlert,
                    colors.warning,
                    &lab.text("app.about.failed"),
                    None,
                ))
                .child(Self::button(
                    style,
                    "retry",
                    ButtonVariant::Secondary,
                    &lab.text("app.update.retry"),
                    None,
                    LabMessage::InstallUpdate,
                )),
            (UpdateSupport::Updatable, UpdateState::Ready(offer)) => content
                .child(Self::status(
                    style,
                    IconName::Check,
                    colors.success,
                    &lab.format("app.about.ready", &version(offer)),
                    None,
                ))
                .child(Self::button(
                    style,
                    "restart",
                    ButtonVariant::Primary,
                    &lab.text("app.update.restart"),
                    None,
                    LabMessage::RestartToUpdate,
                )),
            (UpdateSupport::Updatable, UpdateState::Restarting(offer)) => content.child(Self::status(
                style,
                IconName::Check,
                colors.success,
                &lab.format("app.about.ready", &version(offer)),
                None,
            )),
        }
    }

    fn checked(lab: &Lab) -> String {
        match lab.checked_minutes() {
            None | Some(0) => lab.text("app.about.checkedNow"),
            Some(minutes) if minutes < Self::MINUTES_PER_HOUR => {
                lab.format("app.about.checkedMinutes", &[("minutes", (minutes as f64).into())])
            }
            Some(minutes) => {
                lab.format("app.about.checkedHours", &[("hours", ((minutes / Self::MINUTES_PER_HOUR) as f64).into())])
            }
        }
    }

    fn status(style: &ShellStyle, icon: IconName, tone: Rgba, text: &str, note: Option<String>) -> Element<LabMessage> {
        Element::container()
            .row()
            .align_items(AlignItems::FLEX_START)
            .gap(DesignTokens::SPACE_2)
            .child(
                Element::container()
                    .margin_sides(DesignTokens::SPACE_0_5, 0.0, 0.0, 0.0)
                    .child(Element::icon(IconMark::new(icon, 16.0).color(tone))),
            )
            .child(
                Element::container()
                    .column()
                    .gap(DesignTokens::SPACE_1)
                    .grow(1.0)
                    .min_width_zero()
                    .child(Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_SM, 1.5))))
                    .maybe(note.map(|note| Self::note(style, &note))),
            )
    }

    fn note(style: &ShellStyle, text: &str) -> Element<LabMessage> {
        Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_XS, 1.5).color(style.colors.text_tertiary)))
    }

    fn prose(style: &ShellStyle, text: &str) -> Element<LabMessage> {
        Element::text(TextBlock::plain(text, style.sans(DesignTokens::TEXT_SM, 1.5)))
    }

    fn button(
        style: &ShellStyle,
        name: &str,
        variant: ButtonVariant,
        label: &str,
        icon: Option<IconName>,
        message: LabMessage,
    ) -> Element<LabMessage> {
        Buttons::text(style, Self::key().child(name), variant, ControlSize::Small, label, icon, message)
            .align_self(AlignSelf::FLEX_START)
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
}
