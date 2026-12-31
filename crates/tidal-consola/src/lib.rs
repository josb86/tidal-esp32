//! Lo que se ve y se escribe en el monitor serial. Tampoco depende de la placa:
//! aquí solo se preparan textos, y por eso se puede probar en el PC.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod editor;
mod orden;
mod qr;
mod texto;

pub use editor::{EditorLinea, Tecla};
pub use orden::{Favoritos, Orden};
pub use qr::dibujar_qr;
pub use texto::{mostrar_numerados, mostrar_resultados, EnLinea};
