use std::path::PathBuf;
use std::time::Duration;

pub(crate) async fn choose_music() -> Result<Option<PathBuf>, String> {
    let request = begin(Operation::Music)?;
    path_result(request.wait().await?)
}

pub(crate) async fn choose_resource() -> Result<Option<PathBuf>, String> {
    let request = begin(Operation::Resource)?;
    path_result(request.wait().await?)
}

pub(crate) async fn choose_folder() -> Result<Option<PathBuf>, String> {
    let request = begin(Operation::Folder)?;
    path_result(request.wait().await?)
}

pub(crate) async fn choose_export(name: &str) -> Result<Option<PathBuf>, String> {
    let token = gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        let name = env.new_string(name).map_err(|error| error.to_string())?;
        env.call_method(
            &activity,
            jni::jni_str!("chooseExportFile"),
            jni::jni_sig!("(Ljava/lang/String;)J"),
            &[jni::objects::JValue::Object(&name)],
        )
        .and_then(|value| value.j())
        .map_err(|error| {
            env.exception_clear();
            error.to_string()
        })
    })?;
    let result = Request::new(token).wait().await?;
    if result == "cancelled" {
        Ok(None)
    } else if let Some(path) = result.strip_prefix("ready:") {
        Ok(Some(path.into()))
    } else {
        Err(result.strip_prefix("error:").unwrap_or(&result).to_owned())
    }
}

pub(crate) async fn publish_export() -> Result<(), String> {
    let token = gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        env.call_method(
            &activity,
            jni::jni_str!("currentFileRequest"),
            jni::jni_sig!("()J"),
            &[],
        )
        .and_then(|value| value.j())
        .map_err(|error| {
            env.exception_clear();
            error.to_string()
        })
    })?;
    let request = Request::new(token);
    call_void(jni::jni_str!("publishExportFile"))?;
    let result = request.wait().await?;
    if result == "exported" {
        Ok(())
    } else {
        Err(result.strip_prefix("error:").unwrap_or(&result).to_owned())
    }
}

pub(crate) fn cancel_export() -> Result<(), String> {
    call_void(jni::jni_str!("cancelExportFile"))
}

enum Operation {
    Music,
    Resource,
    Folder,
}

fn begin(operation: Operation) -> Result<Request, String> {
    gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        let method = match operation {
            Operation::Music => jni::jni_str!("chooseMusicFolder"),
            Operation::Resource => jni::jni_str!("chooseResourceFile"),
            Operation::Folder => jni::jni_str!("chooseResourceFolder"),
        };
        let token = env
            .call_method(&activity, method, jni::jni_sig!("()J"), &[])
            .and_then(|value| value.j())
            .map_err(|error| {
                env.exception_clear();
                error.to_string()
            })?;
        Ok(Request::new(token))
    })
}

fn call_void(method: &jni::strings::JNIStr) -> Result<(), String> {
    gpui_android::android::jni::with_env(|env| {
        let activity = gpui_android::android::jni::activity(env)?;
        env.call_method(&activity, method, jni::jni_sig!("()V"), &[])
            .map_err(|error| {
                env.exception_clear();
                error.to_string()
            })?;
        Ok(())
    })
}

struct Request {
    token: i64,
    completed: bool,
}

impl Request {
    fn new(token: i64) -> Self {
        Self {
            token,
            completed: false,
        }
    }

    async fn wait(mut self) -> Result<String, String> {
        loop {
            smol::Timer::after(Duration::from_millis(250)).await;
            let result = gpui_android::android::jni::with_env(|env| {
                let activity = gpui_android::android::jni::activity(env)?;
                let value = env
                    .call_method(
                        &activity,
                        jni::jni_str!("takeMusicFolderResult"),
                        jni::jni_sig!("(J)Ljava/lang/String;"),
                        &[jni::objects::JValue::Long(self.token)],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| {
                        env.exception_clear();
                        error.to_string()
                    })?;
                if value.is_null() {
                    Ok(None)
                } else {
                    Ok(Some(gpui_android::android::jni::get_string(env, &value)))
                }
            })?;
            if let Some(result) = result {
                self.completed = true;
                return Ok(result);
            }
        }
    }
}

impl Drop for Request {
    fn drop(&mut self) {
        if self.completed {
            return;
        }
        let _ = gpui_android::android::jni::with_env(|env| {
            let activity = gpui_android::android::jni::activity(env)?;
            env.call_method(
                &activity,
                jni::jni_str!("abandonFileRequest"),
                jni::jni_sig!("(J)V"),
                &[jni::objects::JValue::Long(self.token)],
            )
            .map_err(|error| {
                env.exception_clear();
                error.to_string()
            })?;
            Ok(())
        });
    }
}

fn path_result(result: String) -> Result<Option<PathBuf>, String> {
    if result == "cancelled" {
        Ok(None)
    } else if let Some(path) = result.strip_prefix("ok:") {
        Ok(Some(path.into()))
    } else {
        Err(result.strip_prefix("error:").unwrap_or(&result).to_owned())
    }
}
