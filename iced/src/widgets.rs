//! Draws its content scaled about the content's centre, for the dialog's and the preview's
//! 0.96 → 1 (SPEC §7). Iced's `float` only transforms while the scale is above 1, so a scale
//! below 1 needs this. Layout is the content's own; only drawing and the cursor are transformed.
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{self, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, mouse, overlay};
use iced::{Element, Event, Length, Rectangle, Size, Transformation, Vector};

pub struct Scaled<'a, Message, Theme, Renderer> {
    content: Element<'a, Message, Theme, Renderer>,
    scale: f32,
}

pub fn scaled<'a, Message, Theme, Renderer>(content: impl Into<Element<'a, Message, Theme, Renderer>>, scale: f32) -> Scaled<'a, Message, Theme, Renderer> {
    Scaled { content: content.into(), scale }
}

impl<Message, Theme, Renderer> Scaled<'_, Message, Theme, Renderer> {
    fn transformation(&self, bounds: Rectangle) -> Transformation {
        let (cx, cy) = (bounds.x + bounds.width / 2.0, bounds.y + bounds.height / 2.0);
        Transformation::translate(cx, cy) * Transformation::scale(self.scale) * Transformation::translate(-cx, -cy)
    }
}

impl<Message, Theme, Renderer> Widget<Message, Theme, Renderer> for Scaled<'_, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let inverse = self.transformation(layout.bounds()).inverse();
        self.content.as_widget_mut().update(tree, event, layout, cursor * inverse, renderer, clipboard, shell, &(*viewport * inverse));
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if self.scale == 1.0 {
            self.content.as_widget().draw(tree, renderer, theme, style, layout, cursor, viewport);
            return;
        }
        let t = self.transformation(layout.bounds());
        let inverse = t.inverse();
        renderer.with_layer(*viewport, |renderer| {
            renderer.with_transformation(t, |renderer| {
                self.content.as_widget().draw(tree, renderer, theme, style, layout, cursor * inverse, &(*viewport * inverse));
            });
        });
    }

    fn mouse_interaction(&self, tree: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle, renderer: &Renderer) -> mouse::Interaction {
        let inverse = self.transformation(layout.bounds()).inverse();
        self.content.as_widget().mouse_interaction(tree, layout, cursor * inverse, &(*viewport * inverse), renderer)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn widget::Operation) {
        self.content.as_widget_mut().operate(tree, layout, renderer, operation);
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        renderer: &Renderer,
        viewport: &Rectangle,
        offset: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(tree, layout, renderer, viewport, offset)
    }
}

impl<'a, Message: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a> From<Scaled<'a, Message, Theme, Renderer>> for Element<'a, Message, Theme, Renderer> {
    fn from(s: Scaled<'a, Message, Theme, Renderer>) -> Self {
        Element::new(s)
    }
}
