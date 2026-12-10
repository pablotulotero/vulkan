use warpui::elements::{
    Container, CrossAxisAlignment, Element, Flex, MouseStateHandle, ParentElement,
};
use warpui::ui_components::button::ButtonVariant;
use warpui::ui_components::components::{Coords, UiComponent, UiComponentStyles};
use warpui::{AppContext, Entity, TypedActionView, View, ViewContext, ViewHandle};

use super::SettingsSection;
use super::settings_page::{
    MatchData, PageType, SettingsPageEvent, SettingsPageMeta, SettingsPageViewHandle,
    SettingsWidget,
};
use crate::appearance::Appearance;
use crate::editor::{
    EditorView, PropagateAndNoOpNavigationKeys, SingleLineEditorOptions, TextOptions,
};
use crate::vulkan_ai::{self, DEFAULT_BASE_URL, DEFAULT_MODEL, VulkanAiConfig};

const INPUT_WIDTH: f32 = 480.;
const LABEL_FONT_SIZE: f32 = 13.;
const HINT_FONT_SIZE: f32 = 12.;

#[derive(Debug, Clone)]
pub enum AiPageAction {
    Save,
    Remove,
}

pub struct AiPageView {
    page: PageType<Self>,
    api_key_editor: ViewHandle<EditorView>,
    model_editor: ViewHandle<EditorView>,
    base_url_editor: ViewHandle<EditorView>,
    status: Option<(String, bool)>,
}

fn single_line_editor(
    is_password: bool,
    placeholder: &str,
    initial: &str,
    ctx: &mut ViewContext<AiPageView>,
) -> ViewHandle<EditorView> {
    ctx.add_typed_action_view(|ctx| {
        let options = SingleLineEditorOptions {
            is_password,
            text: TextOptions::default(),
            propagate_and_no_op_vertical_navigation_keys: PropagateAndNoOpNavigationKeys::Always,
            ..Default::default()
        };
        let mut editor = EditorView::single_line(options, ctx);
        editor.set_placeholder_text(placeholder, ctx);
        if !initial.is_empty() {
            editor.set_buffer_text(initial, ctx);
        }
        editor
    })
}

impl AiPageView {
    pub fn new(ctx: &mut ViewContext<Self>) -> Self {
        let stored = vulkan_ai::current_config().unwrap_or_default();
        Self {
            page: PageType::new_monolith(
                AiPageWidget::default(),
                Some("AI"),
                false,
            ),
            api_key_editor: single_line_editor(true, "API key", &stored.api_key, ctx),
            model_editor: single_line_editor(false, DEFAULT_MODEL, &stored.model, ctx),
            base_url_editor: single_line_editor(false, DEFAULT_BASE_URL, &stored.base_url, ctx),
            status: None,
        }
    }

    fn save(&mut self, ctx: &mut ViewContext<Self>) {
        let config = VulkanAiConfig {
            api_key: self.api_key_editor.as_ref(ctx).buffer_text(ctx).trim().to_owned(),
            model: self.model_editor.as_ref(ctx).buffer_text(ctx).trim().to_owned(),
            base_url: self.base_url_editor.as_ref(ctx).buffer_text(ctx).trim().to_owned(),
        };
        self.status = Some(match vulkan_ai::save(config, ctx) {
            Ok(()) if vulkan_ai::is_configured() => ("Saved.".to_owned(), false),
            Ok(()) => ("API key removed.".to_owned(), false),
            Err(error) => (format!("Could not save to the system keyring: {error}"), true),
        });
        ctx.notify();
    }

    fn remove(&mut self, ctx: &mut ViewContext<Self>) {
        for editor in [&self.api_key_editor, &self.model_editor, &self.base_url_editor] {
            editor.update(ctx, |editor, ctx| editor.clear_buffer(ctx));
        }
        self.save(ctx);
    }
}

impl Entity for AiPageView {
    type Event = SettingsPageEvent;
}

impl TypedActionView for AiPageView {
    type Action = AiPageAction;

    fn handle_action(&mut self, action: &Self::Action, ctx: &mut ViewContext<Self>) {
        match action {
            AiPageAction::Save => self.save(ctx),
            AiPageAction::Remove => self.remove(ctx),
        }
    }
}

impl View for AiPageView {
    fn ui_name() -> &'static str {
        "AiPage"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        self.page.render(self, app)
    }
}

#[derive(Default)]
struct AiPageWidget {
    save_button: MouseStateHandle,
    remove_button: MouseStateHandle,
}

fn labeled_input(
    label: &str,
    hint: &str,
    editor: &ViewHandle<EditorView>,
    appearance: &Appearance,
) -> Box<dyn Element> {
    let ui_builder = appearance.ui_builder();
    Flex::column()
        .with_cross_axis_alignment(CrossAxisAlignment::Start)
        .with_child(
            ui_builder
                .span(label.to_owned())
                .with_style(UiComponentStyles {
                    font_size: Some(LABEL_FONT_SIZE),
                    ..Default::default()
                })
                .build()
                .finish(),
        )
        .with_child(
            Container::new(
                ui_builder
                    .text_input(editor.clone())
                    .with_style(UiComponentStyles {
                        width: Some(INPUT_WIDTH),
                        ..Default::default()
                    })
                    .build()
                    .finish(),
            )
            .with_margin_top(4.)
            .finish(),
        )
        .with_child(
            Container::new(
                ui_builder
                    .span(hint.to_owned())
                    .with_style(UiComponentStyles {
                        font_size: Some(HINT_FONT_SIZE),
                        ..Default::default()
                    })
                    .build()
                    .finish(),
            )
            .with_margin_top(4.)
            .finish(),
        )
        .finish()
}

impl SettingsWidget for AiPageWidget {
    type View = AiPageView;

    fn search_terms(&self) -> &str {
        "ai assistant chat model api key digitalocean inference sonnet claude"
    }

    fn render(
        &self,
        view: &AiPageView,
        appearance: &Appearance,
        _app: &AppContext,
    ) -> Box<dyn Element> {
        let ui_builder = appearance.ui_builder();
        let button = |variant, mouse_state: &MouseStateHandle, label: &str, action: AiPageAction| {
            ui_builder
                .button(variant, mouse_state.clone())
                .with_text_label(label.to_owned())
                .with_style(UiComponentStyles {
                    font_size: Some(14.),
                    padding: Some(Coords::uniform(6.).left(12.).right(12.)),
                    ..Default::default()
                })
                .build()
                .on_click(move |ctx, _, _| ctx.dispatch_typed_action(action.clone()))
                .finish()
        };

        let mut column = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Start)
            .with_child(
                ui_builder
                    .span(
                        "Connects the chat panel and natural-language command search to an \
                         OpenAI-compatible endpoint. The API key is kept in the system keyring."
                            .to_owned(),
                    )
                    .with_soft_wrap()
                    .build()
                    .finish(),
            )
            .with_child(
                Container::new(labeled_input(
                    "API key",
                    "The API key of your DigitalOcean inference endpoint, sent as a Bearer token.",
                    &view.api_key_editor,
                    appearance,
                ))
                .with_margin_top(20.)
                .finish(),
            )
            .with_child(
                Container::new(labeled_input(
                    "Model",
                    &format!("Leave empty for {DEFAULT_MODEL}."),
                    &view.model_editor,
                    appearance,
                ))
                .with_margin_top(20.)
                .finish(),
            )
            .with_child(
                Container::new(labeled_input(
                    "Endpoint",
                    &format!("Leave empty for {DEFAULT_BASE_URL}."),
                    &view.base_url_editor,
                    appearance,
                ))
                .with_margin_top(20.)
                .finish(),
            )
            .with_child(
                Container::new(
                    Flex::row()
                        .with_spacing(8.)
                        .with_child(button(
                            ButtonVariant::Accent,
                            &self.save_button,
                            "Save",
                            AiPageAction::Save,
                        ))
                        .with_child(button(
                            ButtonVariant::Secondary,
                            &self.remove_button,
                            "Remove key",
                            AiPageAction::Remove,
                        ))
                        .finish(),
                )
                .with_margin_top(24.)
                .finish(),
            );

        if let Some((message, is_error)) = &view.status {
            let color = if *is_error {
                appearance.theme().ui_error_color()
            } else {
                appearance.theme().ui_green_color()
            };
            column.add_child(
                Container::new(
                    ui_builder
                        .span(message.clone())
                        .with_style(UiComponentStyles {
                            font_color: Some(color),
                            ..Default::default()
                        })
                        .with_soft_wrap()
                        .build()
                        .finish(),
                )
                .with_margin_top(12.)
                .finish(),
            );
        }
        column.finish()
    }
}

impl SettingsPageMeta for AiPageView {
    fn section() -> SettingsSection {
        SettingsSection::Ai
    }

    fn should_render(&self, _ctx: &AppContext) -> bool {
        true
    }

    fn update_filter(&mut self, query: &str, ctx: &mut ViewContext<Self>) -> MatchData {
        self.page.update_filter(query, ctx)
    }

    fn scroll_to_widget(&mut self, widget_id: &'static str) {
        self.page.scroll_to_widget(widget_id)
    }

    fn clear_highlighted_widget(&mut self) {
        self.page.clear_highlighted_widget();
    }
}

impl From<ViewHandle<AiPageView>> for SettingsPageViewHandle {
    fn from(view_handle: ViewHandle<AiPageView>) -> Self {
        SettingsPageViewHandle::Ai(view_handle)
    }
}
