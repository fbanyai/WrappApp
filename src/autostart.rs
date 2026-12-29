use std::io;

use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};

pub const HIDDEN_ARG: &str = "--hidden";

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
// Task Manager and the Settings app keep their on/off switch here, not in the `Run` key.
const APPROVED_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const VALUE_NAME: &str = "WrappApp";

/// True if Windows starts this executable at login.
pub fn is_enabled() -> bool {
    let current_user = RegKey::predef(HKEY_CURRENT_USER);
    let registered = current_user
        .open_subkey(RUN_KEY)
        .and_then(|key| key.get_value::<String, _>(VALUE_NAME));
    let (Ok(registered), Ok(expected)) = (registered, command()) else {
        return false;
    };
    // An odd first byte means that the user switched the entry off. No value means on.
    let switched_off = current_user
        .open_subkey(APPROVED_KEY)
        .and_then(|key| key.get_raw_value(VALUE_NAME))
        .is_ok_and(|value| value.bytes.first().is_some_and(|byte| byte & 1 == 1));
    registered == expected && !switched_off
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    if !enabled {
        return delete_value(RUN_KEY);
    }
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN_KEY)?;
    key.set_value(VALUE_NAME, &command()?)?;
    delete_value(APPROVED_KEY)
}

fn command() -> io::Result<String> {
    let path = std::env::current_exe()?;
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("The path of the app is not valid Unicode"))?;
    Ok(format!("\"{path}\" {HIDDEN_ARG}"))
}

fn delete_value(key: &str) -> io::Result<()> {
    let result = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(key, KEY_SET_VALUE)
        .and_then(|key| key.delete_value(VALUE_NAME));
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}
