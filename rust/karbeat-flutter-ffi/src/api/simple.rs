#[cfg(target_os = "android")]
use jni::{
    errors::Error,
    objects::JClass,
    sys::{JNI_VERSION_1_6, jint},
};
use karbeat_audio::{context::DawContext as CoreDawContext, init::init_engine};
use karbeat_core::core::mitigation::crash::install_panic_hook;
use karbeat_core_api::{self as api, jobs::set_runtime_provider};
#[cfg(target_os = "android")]
use once_cell::sync::OnceCell;

#[cfg(target_os = "android")]
use jni::{objects::JObject, refs::Global};

use crate::api::{context::DawContext, jobs::frb_runtime_handle};
use crate::init_logger;
use crate::plugin_events::start_plugin_event_worker;
#[cfg(target_os = "android")]
use std::ffi::c_void;

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    flutter_rust_bridge::setup_default_user_utils();
    init_logger();
    install_panic_hook();
    set_runtime_provider(frb_runtime_handle);
    tracing::info!("FRB Base Utilities Initialized");
}

#[flutter_rust_bridge::frb(sync)]
pub fn create_daw_context() -> DawContext {
    let external_plugins = karbeat_host::PluginHostService::start(
        karbeat_vst3::Vst3Executor,
        karbeat_clap::ClapExecutor,
        karbeat_lv2::Lv2Executor,
    )
    .unwrap_or_else(|error| {
        tracing::error!("External plugin host failed to start: {error}");
        karbeat_host::HostClient::unavailable()
    });
    let mut context = CoreDawContext::with_external_plugins(external_plugins);

    // Start the audio thread and connect the ring buffers
    init_engine(&mut context);

    tracing::info!("DAW Engine System Started. Yielding Context to Flutter.");
    let context = DawContext::new(context);
    start_plugin_event_worker(&context);
    context
}

#[flutter_rust_bridge::frb(sync)]
pub fn get_history_limit(ctx: &DawContext) -> u32 {
    api::history_limit(&ctx.read()) as u32
}

pub fn set_history_limit(ctx: &DawContext, limit: u32) -> Result<u32, String> {
    api::set_history_limit(&mut ctx.project_write(), limit as usize)
        .map(|applied| applied as u32)
        .map_err(|error| error.to_string())
}

// ============================================================================
// ANDROID CONTEXT INITIALIZATION (JNI)
// ============================================================================

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn JNI_OnLoad(vm: jni::JavaVM, _res: *mut c_void) -> jint {
    tracing::info!("JNI_OnLoad Triggered in Rust");

    // Upgrade the JavaVM pointer to a safe JNIEnv using the closure API
    let _outcome = vm.with_top_local_frame(|env| -> Result<(), Error> {
        // You can safely use the `env` inside this block.
        // For example, this is the perfect place to do `env.find_class()`
        // lookups once and cache the GlobalRefs for later use.

        Ok(())
    });

    // If you actually needed to handle the error when getting the env,
    // you could do: `.expect("Cannot get reference to the JNIEnv");` on _outcome.

    JNI_VERSION_1_6
}

// We need a safe, static place to store the Global Reference so it is never dropped.
#[cfg(target_os = "android")]
static ANDROID_CONTEXT: OnceCell<Global<JObject<'static>>> = OnceCell::new();

#[cfg(target_os = "android")]
#[no_mangle]
pub unsafe extern "C" fn Java_app_digidaw_Digidaw_MainActivity_initRust(
    mut unowned_env: jni::EnvUnowned,
    _class: JClass,
    context: JObject,
) {
    tracing::info!("Initializing ndk-context from Kotlin...");

    let _outcome = unowned_env.with_env(|env| -> Result<(), Error> {
        let vm = env.get_java_vm()?;

        // Upgrade the temporary Local Reference to a permanent Global Reference
        let global_context = env.new_global_ref(&context)?;

        // Store it statically so it lives forever (ignoring errors if it's already set)
        let _ = ANDROID_CONTEXT.set(global_context);

        // Extract the raw pointer from our safely stored Global Reference
        let global_context_raw = ANDROID_CONTEXT.get().unwrap().as_raw();

        // Pass the global pointer to ndk-context
        ndk_context::initialize_android_context(
            vm.get_raw() as *mut c_void,
            global_context_raw as *mut c_void,
        );

        Ok(())
    });

    tracing::info!("ndk-context initialized successfully!");
}
