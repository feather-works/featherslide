//! Compatibilidade: caminhos `crate::tema::*` existentes no FeatherSlide.
//! O tema da suíte é mantido exclusivamente no crate `feather-ui`.
pub use feather_ui::tema::*;

/// Espaço à direita do que rola, para a barra (10) não cobrir os campos.
pub const FOLGA_DA_BARRA: pelicano::Padding = pelicano::Padding { top: 0.0, right: 16.0, bottom: 0.0, left: 0.0 };
