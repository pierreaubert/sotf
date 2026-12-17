#[allow(
    dead_code,
    reason = "Used by app/OAuth browser flows across binary and feature targets"
)]
pub(crate) fn open(cx: &mut gpui::App, url: &str) {
    #[cfg(target_os = "android")]
    {
        let _ = cx;
        if let Err(error) = open_android(url) {
            log::warn!("Could not open browser: {error}");
        }
    }
    #[cfg(not(target_os = "android"))]
    cx.open_url(url);
}

#[cfg(target_os = "android")]
pub(crate) fn open_android(url: &str) -> Result<(), String> {
    gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        let url = env.new_string(url).map_err(|error| error.to_string())?;
        env.call_method(
            &activity,
            jni::jni_str!("openExternalUrl"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[jni::objects::JValue::Object(&url)],
        )
        .map_err(|error| {
            env.exception_clear();
            error.to_string()
        })?;
        Ok(())
    })
}
