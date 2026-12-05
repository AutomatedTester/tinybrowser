#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RendererSandbox {
    #[default]
    Enabled,
    Disabled,
}
