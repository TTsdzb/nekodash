mod app;
pub use app::Dashboard;

#[nsh_core::prelude::native_module("nekodash/native")]
fn native(registry: &mut nsh_core::prelude::Registry) {
    registry.register::<Dashboard>();
}
