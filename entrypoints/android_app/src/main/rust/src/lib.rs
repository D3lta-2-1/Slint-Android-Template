use android_activity::AndroidApp;

#[cfg(target_os = "android")]
//#[export_name = "main"]
#[no_mangle]
pub fn android_main(app: AndroidApp) {
    extern crate android_logger;
    slint::android::init(app).unwrap();
    gui::entrypoint().unwrap();
}
