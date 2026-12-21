//! The functions the USB port offers, which init sets up as
//! `sys.usb.config` asks. While the recovery waits the port rests: it
//! offers adb while adb is on, and files over MTP while file transfer is
//! on, each whatever the other does, and nothing with both off.

use crate::{prop, set_prop, wait_prop};
use anyhow::{ensure, Context, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

static ADB: AtomicBool = AtomicBool::new(true);
static MTP: AtomicBool = AtomicBool::new(false);

/// What the port offers while nothing else has it.
pub fn resting() -> &'static str {
    rest(ADB.load(Ordering::Relaxed), MTP.load(Ordering::Relaxed))
}

/// What a port at rest offers with `adb` and file transfer each on or off.
fn rest(adb: bool, mtp: bool) -> &'static str {
    match (adb, mtp) {
        (true, true) => "mtp,adb",
        (true, false) => "adb",
        (false, true) => "mtp",
        (false, false) => "none",
    }
}

/// Whether a port offering `config` offers MTP.
pub fn offers_mtp(config: &str) -> bool {
    config.split(',').any(|function| function == "mtp")
}

/// Whether the port offers adb while it rests.
pub fn set_adb(on: bool) {
    ADB.store(on, Ordering::Relaxed);
}

/// Whether the port offers MTP while it rests: from when its function has
/// its descriptors until it goes.
pub fn set_mtp(on: bool) {
    MTP.store(on, Ordering::Relaxed);
}

/// Ask init for `config` and wait until it is in place. Going to "none"
/// also waits for adbd to be gone, so its function is free.
pub fn set(config: &str, timeout: Duration) -> Result<()> {
    if config != "none" && prop("sys.usb.state").as_deref() == Some(config) {
        return Ok(());
    }
    set_prop("sys.usb.config", config)?;
    wait_prop("sys.usb.state", config, timeout)?;
    if config == "none" {
        let start = Instant::now();
        while !matches!(prop("init.svc.adbd").as_deref(), None | Some("stopped")) {
            ensure!(start.elapsed() < timeout, "adbd still runs {} ms after the port went to none", timeout.as_millis());
            thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(())
}

/// Hand the port to `config` through "none", which stops the programs
/// serving it and takes every function off; init then sets the port up
/// once the programs behind the new configuration are ready. A port that
/// holds nothing already is not asked for "none" again: init would run its
/// rule for "none" once more, after `config` is asked for, and the rule's
/// last line writes whatever is asked for then as the port's state, before
/// the port is set up.
pub fn switch(config: &str, timeout: Duration) -> Result<()> {
    let serving = prop("sys.usb.state").unwrap_or_default();
    if serving == config {
        return Ok(());
    }
    // A port that only gains a function is asked for the new configuration
    // directly. adb and mtp,adb both serve the adb function, so turning file
    // transfer on adds one beside it: going through "none" for that would stop
    // adbd, and adbd's going clears the MTP function's readiness with it
    // (skyward-mtp.rc), which nothing sets again - the rule binding the port
    // would never fire and the port would stay unbound. Only a function that
    // has to come off needs the port taken down.
    let (have, want) = (functions_of(&serving), functions_of(config));
    if config != "none" && !serving.is_empty() && have.iter().all(|function| want.contains(function)) {
        return hand_over(config, timeout);
    }
    // A port that holds nothing already is not asked for "none" again: init
    // would run its rule for "none" once more, after `config` is asked for,
    // and the rule's last line writes whatever is asked for then as the
    // port's state, before the port is set up.
    let holds_nothing = [prop("sys.usb.config"), prop("sys.usb.state")].iter().all(|held| held.as_deref() == Some("none"));
    if !holds_nothing {
        set("none", timeout)?;
    }
    if config == "none" {
        return Ok(());
    }
    hand_over(config, timeout)
}

/// The functions a configuration names, in the order it names them.
fn functions_of(config: &str) -> Vec<&str> {
    config.split(',').filter(|function| !function.is_empty()).collect()
}

/// Ask init for `config`; where it does not come, put the port back on what it
/// offers without it. The port is unbound by then, and init binds the
/// configuration asked for only once the programs behind it are ready: where
/// one is not ready within the wait, the phone would be left unreachable with
/// nothing on screen to say so. adb needs only adbd, which is up by then.
fn hand_over(config: &str, timeout: Duration) -> Result<()> {
    match set(config, timeout) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = set(rest(ADB.load(Ordering::Relaxed) || config.contains("adb"), false), timeout);
            Err(e).with_context(|| format!("the port did not take {config}, and was put back on adb"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_port_at_rest_offers_what_each_switch_says_whatever_the_other_does() {
        assert_eq!(rest(true, false), "adb");
        assert_eq!(rest(true, true), "mtp,adb");
        assert_eq!(rest(false, true), "mtp", "file transfer goes on with adb off");
        assert_eq!(rest(false, false), "none", "and with both off the port offers nothing");
    }

    #[test]
    fn a_configuration_tells_whether_it_offers_mtp() {
        assert!(offers_mtp("mtp,adb") && offers_mtp("mtp"));
        assert!(!offers_mtp("adb") && !offers_mtp("none") && !offers_mtp("sideload") && !offers_mtp("fastboot"));
    }
}
