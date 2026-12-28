//! VLESS outbound handler and reusable carrier backends.

pub(crate) mod cool;
pub(crate) use honk_proto_vless::encryption;
mod handler;
pub(crate) mod mux;

pub use cool::{VlessXudpTransport, is_vless_source_post_admission_cancel};
pub use handler::{VLessHandler, VisionSplice};
pub(crate) use handler::{is_plain_vless_tcp, try_unwrap_plain_vless_tcp};
