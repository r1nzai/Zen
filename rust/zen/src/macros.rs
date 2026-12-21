/// Makes a component styleable as any element (its `style` goes over its own look) and able to
/// hold children (its `children`).
macro_rules! styled_parent {
    ($component:ty) => {
        impl gpui::Styled for $component {
            fn style(&mut self) -> &mut gpui::StyleRefinement {
                &mut self.style
            }
        }

        impl gpui::ParentElement for $component {
            fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
                self.children.extend(elements)
            }
        }
    };
}

pub(crate) use styled_parent;
