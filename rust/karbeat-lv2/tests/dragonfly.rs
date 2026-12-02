//! Opt-in editor test with Dragonfly Room Reverb, a DPF plugin whose editor draws with GLX:
//! DRAGONFLY_LV2_PATH=/usr/lib64/lv2/DragonflyRoomReverb.lv2 cargo test -p karbeat-lv2 --test dragonfly -- --ignored --test-threads=1
//!
//! Flutter's Linux embedder keeps an EGL context current on the GTK main thread. This test makes
//! an EGL context current on its main thread the same way, then opens the editor through the
//! native runtime. libglvnd refuses `glXMakeCurrent` while a foreign EGL context is current on
//! the calling thread, and DPF's X error then exits the process, so plugin code must never run
//! on the embedder's thread: the native UI owner is a thread of its own. Needs a display.
//!
//! The suite is compiled only on Linux; other platforms build an empty `main` because this
//! target runs without the libtest harness.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "integration test setup failures should fail the test"
)]

fn main() {
    #[cfg(target_os = "linux")]
    dragonfly::main();
}

#[cfg(target_os = "linux")]
#[path = "support/x11_editor.rs"]
#[allow(
    dead_code,
    reason = "this suite uses only the native-runtime editor path"
)]
mod x11_editor;

#[cfg(target_os = "linux")]
#[allow(
    clippy::multiple_unsafe_ops_per_block,
    reason = "a test fixture that drives one EGL call sequence"
)]
mod egl {
    use libloading::{Library, Symbol};
    use std::{
        ffi::{c_int, c_uint, c_void},
        ptr::null_mut,
    };

    type Handle = *mut c_void;
    type MakeCurrent = unsafe extern "C" fn(Handle, Handle, Handle, Handle) -> c_uint;
    type GetCurrentContext = unsafe extern "C" fn() -> Handle;

    const EGL_NONE: c_int = 0x3038;
    const EGL_SURFACE_TYPE: c_int = 0x3033;
    const EGL_PBUFFER_BIT: c_int = 0x0001;
    const EGL_RENDERABLE_TYPE: c_int = 0x3040;
    const EGL_OPENGL_ES2_BIT: c_int = 0x0004;
    const EGL_CONTEXT_CLIENT_VERSION: c_int = 0x3098;
    const EGL_WIDTH: c_int = 0x3057;
    const EGL_HEIGHT: c_int = 0x3056;
    const EGL_OPENGL_ES_API: c_uint = 0x30A0;

    /// An OpenGL ES context made current on the calling thread against a 1×1 pbuffer.
    pub struct CurrentContext {
        library: Library,
        context: Handle,
    }

    impl CurrentContext {
        pub fn make_current() -> Self {
            // SAFETY: every symbol is an EGL 1.4 entry point called with its C signature, and
            // the attribute lists are EGL_NONE-terminated arrays that outlive each call.
            unsafe {
                let library = Library::new("libEGL.so.1").unwrap();
                let get_display: Symbol<unsafe extern "C" fn(Handle) -> Handle> =
                    library.get(b"eglGetDisplay\0").unwrap();
                let initialize: Symbol<
                    unsafe extern "C" fn(Handle, *mut c_int, *mut c_int) -> c_uint,
                > = library.get(b"eglInitialize\0").unwrap();
                let bind_api: Symbol<unsafe extern "C" fn(c_uint) -> c_uint> =
                    library.get(b"eglBindAPI\0").unwrap();
                let choose_config: Symbol<
                    unsafe extern "C" fn(
                        Handle,
                        *const c_int,
                        *mut Handle,
                        c_int,
                        *mut c_int,
                    ) -> c_uint,
                > = library.get(b"eglChooseConfig\0").unwrap();
                let create_context: Symbol<
                    unsafe extern "C" fn(Handle, Handle, Handle, *const c_int) -> Handle,
                > = library.get(b"eglCreateContext\0").unwrap();
                let create_pbuffer: Symbol<
                    unsafe extern "C" fn(Handle, Handle, *const c_int) -> Handle,
                > = library.get(b"eglCreatePbufferSurface\0").unwrap();
                let make_current: Symbol<MakeCurrent> = library.get(b"eglMakeCurrent\0").unwrap();

                let display = get_display(null_mut());
                assert!(!display.is_null(), "no EGL display");
                assert_ne!(initialize(display, null_mut(), null_mut()), 0);
                assert_ne!(bind_api(EGL_OPENGL_ES_API), 0);
                let config_attributes = [
                    EGL_SURFACE_TYPE,
                    EGL_PBUFFER_BIT,
                    EGL_RENDERABLE_TYPE,
                    EGL_OPENGL_ES2_BIT,
                    EGL_NONE,
                ];
                let mut config = null_mut();
                let mut count = 0;
                assert_ne!(
                    choose_config(
                        display,
                        config_attributes.as_ptr(),
                        &mut config,
                        1,
                        &mut count
                    ),
                    0
                );
                assert_eq!(count, 1, "no pbuffer-capable EGL config");
                let context_attributes = [EGL_CONTEXT_CLIENT_VERSION, 2, EGL_NONE];
                let context =
                    create_context(display, config, null_mut(), context_attributes.as_ptr());
                assert!(!context.is_null(), "EGL context creation failed");
                let surface_attributes = [EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_NONE];
                let surface = create_pbuffer(display, config, surface_attributes.as_ptr());
                assert!(!surface.is_null(), "EGL pbuffer creation failed");
                assert_ne!(make_current(display, surface, surface, context), 0);
                Self { library, context }
            }
        }

        pub fn is_current(&self) -> bool {
            // SAFETY: eglGetCurrentContext takes no arguments and only reads thread state.
            unsafe {
                let current: Symbol<GetCurrentContext> =
                    self.library.get(b"eglGetCurrentContext\0").unwrap();
                current() == self.context
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod dragonfly {
    use super::{egl::CurrentContext, x11_editor::exercise_native_editor};
    use karbeat_host_api::ProcessingConfig;
    use karbeat_lv2::world;
    use std::{
        env::{args, var_os},
        path::PathBuf,
    };

    const ROOM_REVERB: &str = "urn:dragonfly:room";

    pub(super) fn main() {
        if var_os("DRAGONFLY_LV2_PATH").is_none() && !args().any(|arg| arg == "--ignored") {
            return;
        }
        let path = var_os("DRAGONFLY_LV2_PATH").map_or_else(
            || PathBuf::from("/usr/lib64/lv2/DragonflyRoomReverb.lv2"),
            PathBuf::from,
        );
        let descriptor = world::probe_bundle(&path)
            .unwrap()
            .into_iter()
            .find(|plugin| plugin.identity.native_id == ROOM_REVERB)
            .unwrap();
        let egl = CurrentContext::make_current();
        exercise_native_editor(
            descriptor,
            ProcessingConfig {
                sample_rate: 48_000.0,
                max_block_size: 256,
                main_input_channels: 2,
                main_output_channels: 2,
                sidechain_channels: 0,
                offline: false,
            },
        );
        assert!(
            egl.is_current(),
            "the native runtime must restore the EGL context it released"
        );
    }
}
