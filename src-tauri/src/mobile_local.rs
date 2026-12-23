//! Native-only directory provider. UI stores opaque root ids; audio receives owned read handles.
use psysonic_core::local_media::{AuthorizedReader, LocalProvider, ProviderSnapshot};
use std::fs::File;
use std::os::fd::FromRawFd;

pub(crate) fn provider(_: &tauri::AppHandle) -> LocalProvider {
    LocalProvider::new(platform::list, platform::open)
}

#[cfg(target_os = "android")]
mod platform {
    use super::*;
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::refs::Reference;
    use jni::{jni_sig, jni_str, JavaVM};

    fn bridge_error(operation: &str, error: jni::errors::Error) -> String {
        crate::app_eprintln!("[mobile-local] JNI {operation}: {error:?}");
        format!("Android directory provider {operation} failed: {error}")
    }

    pub fn list(root: &str) -> Result<ProviderSnapshot, String> {
        let ctx =
            tao::platform::android::prelude::main_android_context().ok_or("No Android context")?;
        let vm = unsafe { JavaVM::from_raw(ctx.java_vm.cast()) };
        let json = vm
            .attach_current_thread(|env| -> Result<String, jni::errors::Error> {
                // Tao owns this global reference; borrow its pointer only long enough to
                // make our own thread-local reference. Never take global ownership.
                let borrowed =
                    unsafe { <JObject as Reference>::kind_from_raw(ctx.context_jobject.cast()) };
                let context = env.new_local_ref(&borrowed)?;
                let loader = env
                    .call_method(
                        &context,
                        jni_str!("getClassLoader"),
                        jni_sig!("()Ljava/lang/ClassLoader;"),
                        &[],
                    )?
                    .l()?;
                let name = env.new_string("dev.psysonic.player.PsysonicLocalLibrary")?;
                let class = env
                    .call_method(
                        &loader,
                        jni_str!("loadClass"),
                        jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                        &[JValue::Object(name.as_ref())],
                    )?
                    .l()?;
                let class = env.cast_local::<JClass>(class)?;
                let root = env.new_string(root)?;
                let result = env
                    .call_static_method(
                        &class,
                        jni_str!("list"),
                        jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;"),
                        &[JValue::Object(&context), JValue::Object(root.as_ref())],
                    )?
                    .l()?;
                let result = env.cast_local::<JString>(result)?;
                let text = env.get_string(&result)?.to_string();
                Ok(text)
            })
            .map_err(|error| bridge_error("list", error))?;
        serde_json::from_str(&json).map_err(|error| {
            crate::app_eprintln!("[mobile-local] invalid list JSON: {error}");
            format!("Android directory provider returned invalid metadata: {error}")
        })
    }
    pub fn open(root: &str, locator: &str) -> Result<AuthorizedReader, String> {
        let ctx =
            tao::platform::android::prelude::main_android_context().ok_or("No Android context")?;
        let vm = unsafe { JavaVM::from_raw(ctx.java_vm.cast()) };
        let fd = vm
            .attach_current_thread(|env| -> Result<i32, jni::errors::Error> {
                // Tao owns this global reference; borrow its pointer only long enough to
                // make our own thread-local reference. Never take global ownership.
                let borrowed =
                    unsafe { <JObject as Reference>::kind_from_raw(ctx.context_jobject.cast()) };
                let context = env.new_local_ref(&borrowed)?;
                let loader = env
                    .call_method(
                        &context,
                        jni_str!("getClassLoader"),
                        jni_sig!("()Ljava/lang/ClassLoader;"),
                        &[],
                    )?
                    .l()?;
                let name = env.new_string("dev.psysonic.player.PsysonicLocalLibrary")?;
                let class = env
                    .call_method(
                        &loader,
                        jni_str!("loadClass"),
                        jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                        &[JValue::Object(name.as_ref())],
                    )?
                    .l()?;
                let class = env.cast_local::<JClass>(class)?;
                let root = env.new_string(root)?;
                let locator = env.new_string(locator)?;
                env.call_static_method(
                    &class,
                    jni_str!("open"),
                    jni_sig!("(Landroid/content/Context;Ljava/lang/String;Ljava/lang/String;)I"),
                    &[
                        JValue::Object(&context),
                        JValue::Object(root.as_ref()),
                        JValue::Object(locator.as_ref()),
                    ],
                )?
                .i()
            })
            .map_err(|error| bridge_error("open", error))?;
        if fd < 0 {
            return Err("Original unavailable or not seekable".into());
        }
        // Kotlin detachFd transfers ownership of this descriptor.
        AuthorizedReader::new(unsafe { File::from_raw_fd(fd) }, None)
    }
}

#[cfg(target_os = "ios")]
mod platform {
    use super::*;
    use objc2::{msg_send, rc::Retained, runtime::AnyClass};
    use objc2_foundation::NSString;
    use serde::Deserialize;
    use std::ffi::{c_char, CStr};
    use std::sync::Mutex;
    static PICKER: Mutex<Option<tokio::sync::oneshot::Sender<String>>> = Mutex::new(None);
    fn bridge() -> Result<&'static AnyClass, String> {
        AnyClass::get(c"PsysonicLocalLibrary").ok_or("Native directory bridge unavailable".into())
    }
    pub fn list(root: &str) -> Result<ProviderSnapshot, String> {
        let bridge = bridge()?;
        let id = NSString::from_str(root);
        let result: Option<Retained<NSString>> = unsafe { msg_send![bridge,list:&*id] };
        let json = result
            .ok_or("Directory permission or provider unavailable")?
            .to_string();
        serde_json::from_str(&json).map_err(|_| "Directory provider unavailable".into())
    }
    #[derive(Deserialize)]
    struct Opened {
        fd: i32,
        token: String,
    }
    pub fn open(root: &str, locator: &str) -> Result<AuthorizedReader, String> {
        let bridge = bridge()?;
        let id = NSString::from_str(root);
        let locator = NSString::from_str(locator);
        let result: Option<Retained<NSString>> =
            unsafe { msg_send![bridge,open:&*id,locator:&*locator] };
        let json = result
            .ok_or("Original unavailable or not seekable")?
            .to_string();
        let opened: Opened = serde_json::from_str(&json).map_err(|_| "Original unavailable")?;
        if opened.fd < 0 {
            return Err("Original unavailable".into());
        }
        // Swift retains one scoped root until this reader is dropped.
        let token = opened.token;
        AuthorizedReader::new(
            unsafe { File::from_raw_fd(opened.fd) },
            Some(Box::new(move || {
                if let Ok(bridge) = crate::mobile_local::platform::bridge() {
                    let token = NSString::from_str(&token);
                    let _: () = unsafe { msg_send![bridge,release:&*token] };
                }
            })),
        )
    }
    #[unsafe(no_mangle)]
    pub extern "C" fn psysonic_local_root_selected(result: *const c_char) {
        if result.is_null() {
            return;
        }
        let s = unsafe { CStr::from_ptr(result) }
            .to_string_lossy()
            .into_owned();
        if let Ok(mut slot) = PICKER.lock() {
            if let Some(sender) = slot.take() {
                let _ = sender.send(s);
            }
        }
    }
    pub async fn choose(app: tauri::AppHandle) -> Result<Vec<String>, String> {
        bridge()?;
        let (tx, rx) = tokio::sync::oneshot::channel();
        {
            let mut slot = PICKER.lock().map_err(|_| "Picker unavailable")?;
            if slot.is_some() {
                return Err("Picker already open".into());
            }
            *slot = Some(tx);
        }
        if let Err(err) = app.run_on_main_thread(|| {
            if let Ok(bridge) = bridge() {
                let _: () = unsafe { msg_send![bridge, choose] };
            }
        }) {
            let _ = PICKER.lock().map(|mut slot| slot.take());
            return Err(err.to_string());
        }
        let result = rx.await.map_err(|_| "Picker interrupted")?;
        Ok((!result.is_empty()).then_some(result).into_iter().collect())
    }
}
#[cfg(target_os = "ios")]
pub use platform::choose;
