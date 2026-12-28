use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use lfff_lib::arb::ArbVerdict;
use lfff_lib::flasher::{
    FastbootdStatus, FirmwareSource, FlashOptions, FlashProgress, SnapdragonRoute, collect_images,
    collect_images_from_source, fastbootd_status, is_preloader, is_xbl_abl,
    run_flash_session_with_log,
};

use crate::output::{
    interactive, offer_wipe_and_reboot, print_check_report, print_summary, prompt, require_tools,
};

/// Ask the user which flash method to use. Flashing never starts without an
/// explicit choice — there is no platform auto-detection.
/// Returns the method as `--method` spells it.
fn prompt_flash_method() -> Option<&'static str> {
    eprintln!(
        "\n{}",
        "── Flash method ─────────────────────────────────────────".dimmed()
    );
    eprintln!("  Select the flash method for your device:");
    eprintln!();
    eprintln!(
        "  [1] Snapdragon (Qualcomm) — by the firmware's Android: up to 16 the modem through the bootloader, 17 everything in fastbootd, unknown asks; ARB check"
    );
    eprintln!("  [2] MediaTek              — everything flashed in fastbootd, xbl/abl skipped");
    eprintln!(
        "  [3] Snapdragon via bootloader — modem through the bootloader for any firmware (refused for Android 17, except realme GT Neo 5)"
    );
    eprintln!(
        "  [4] Snapdragon in fastbootd   — everything in fastbootd for any firmware, the phone switches slots"
    );
    eprintln!("  [q] Abort");

    loop {
        let c = prompt("\n  Choice", "");
        match c.as_str() {
            "1" => return Some("snapdragon"),
            "2" => return Some("mtk"),
            "3" => return Some("snapdragon-bootloader"),
            "4" => return Some("snapdragon-fastbootd"),
            "q" | "Q" => return None,
            _ => eprintln!("  Enter 1, 2, 3, 4 or q"),
        }
    }
}

/// The firmware does not say its Android version, so the Snapdragon route
/// has no default: ask. `Some(true)` is everything in fastbootd.
fn prompt_route_unknown_android() -> Option<bool> {
    eprintln!(
        "\n{}",
        "── Modem route ──────────────────────────────────────────".dimmed()
    );
    eprintln!("  The firmware's Android version is unknown. How should the modem be flashed?");
    eprintln!();
    eprintln!("  [1] Through the bootloader — for Android 16 and older");
    eprintln!(
        "  [2] Everything in fastbootd — needed for Android 17 (ColorOS 17 through the bootloader can brick the phone); the phone switches slots"
    );
    eprintln!("  [q] Abort");
    loop {
        match prompt("\n  Choice", "").as_str() {
            "1" => return Some(false),
            "2" => return Some(true),
            "q" | "Q" => return None,
            _ => eprintln!("  Enter 1, 2 or q"),
        }
    }
}

/// ARB confirmation gate for Snapdragon firmware. Must be confirmed BEFORE
/// the final flash confirmation. Returns false when the user aborts.
fn arb_gate(dir: &std::path::Path) -> bool {
    eprintln!(
        "\n{}",
        "── ARB (Anti-Rollback) warning ──────────────────────────".dimmed()
    );
    match lfff_lib::arb::firmware_arb(dir) {
        ArbVerdict::Known(v) if v > 0 => {
            eprintln!(
                "  {}",
                format!(
                    "Firmware ARB = {}. Flashing will permanently raise the anti-rollback counter.",
                    v
                )
                .yellow()
            );
            eprintln!(
                "  {}",
                "You will NOT be able to downgrade to firmware with a lower ARB afterwards."
                    .dimmed()
            );
        }
        ArbVerdict::Known(_) => {
            eprintln!(
                "  {}",
                "Firmware ARB = 0, but the device's current ARB level cannot be verified.".yellow()
            );
            eprintln!(
                "  {}",
                "If the device already has ARB > 0, this firmware will not boot.".dimmed()
            );
        }
        ArbVerdict::Unparsed => {
            eprintln!(
                "  {}",
                "Firmware ARB version is unknown (xbl_config could not be parsed).".yellow()
            );
        }
        ArbVerdict::NotFound => {
            eprintln!(
                "  {}",
                "xbl_config.img not found — firmware ARB version is unknown.".yellow()
            );
        }
    }
    let ans = prompt(
        "\n  Type YES to confirm the ARB warning, anything else to abort",
        "",
    );
    ans == "YES"
}

fn confirm_fastbootd_status(serial: Option<&str>) -> bool {
    match fastbootd_status(serial) {
        FastbootdStatus::Fastbootd => true,
        FastbootdStatus::UserspaceFastboot => {
            eprintln!(
                "\n{}",
                "── Fastbootd label warning ──────────────────────────────".dimmed()
            );
            eprintln!(
                "  {}",
                "Device reports userspace fastboot, but it is listed as plain 'fastboot'.".yellow()
            );
            eprintln!("  {}", "This is a known OnePlus / OPPO / Realme issue: fastbootd may be usable even when the mode label does not say fastbootd.".dimmed());
            eprintln!(
                "  {}",
                "Continuing will flash dynamic partitions from this userspace fastboot session."
                    .dimmed()
            );
            let ans = prompt("\n  Continue anyway? (continue/stop)", "stop");
            ans.eq_ignore_ascii_case("continue")
        }
        FastbootdStatus::BootloaderFastboot | FastbootdStatus::UnknownFastboot => {
            eprintln!(
                "\n{}",
                "── Fastbootd warning ────────────────────────────────────".dimmed()
            );
            eprintln!(
                "  {}",
                "Device is not confirmed as fastbootd/userspace fastboot.".yellow()
            );
            eprintln!("  {}", "Dynamic partition flashing may fail unless your device supports flashing them from this mode.".dimmed());
            let ans = prompt("\n  Continue anyway? (continue/stop)", "stop");
            ans.eq_ignore_ascii_case("continue")
        }
        FastbootdStatus::NotFound => {
            eprintln!(
                "{} {}",
                "✗".red().bold(),
                "No fastboot device found. Aborting.".red()
            );
            false
        }
    }
}

/// What the flash may do to super's layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuperMode {
    /// Keep the phone's layout (`--no-rebuild-super`).
    Keep,
    /// Rebuild it when the slot being flashed is empty (the default).
    RebuildWhenEmpty,
    /// Custom ROM: always wipe it and rebuild from the ROM (`--custom-rom`).
    CustomRom,
}

#[allow(clippy::too_many_arguments)]
pub fn run(
    source: &FirmwareSource,
    serial: Option<&str>,
    method: Option<&str>,
    dry_run: bool,
    skip_xbl_abl: bool,
    skip_preloader: bool,
    super_mode: SuperMode,
    root: Option<lfff_lib::root::RootFork>,
) -> i32 {
    let custom_rom = super_mode == SuperMode::CustomRom;
    let dir = source.path();
    if !dir.is_dir() {
        eprintln!(
            "{} {}",
            "✗".red().bold(),
            format!("Not a directory: {}", dir.display()).red()
        );
        return 1;
    }

    eprintln!(
        "\n{}",
        "── Dependency check ─────────────────────────────────────".dimmed()
    );
    let ok = require_tools(&["fastboot"]);
    eprintln!(
        "{}\n",
        "────────────────────────────────────────────────────────".dimmed()
    );
    if !ok {
        eprintln!(
            "{} {}",
            "✗".red().bold(),
            "fastboot is required for flashing. Aborting.".red()
        );
        return 1;
    }

    let images = if source.is_source() {
        collect_images_from_source(dir)
    } else {
        collect_images(dir)
    };
    if images.is_empty() {
        eprintln!(
            "{} {}",
            "✗".red().bold(),
            format!("No .img files found in {}", dir.display()).red()
        );
        return 1;
    }

    // Flashing is confirmed by a person, never by a pipe: without a terminal
    // only a dry run with the method on the command line can go ahead.
    if !interactive() && (!dry_run || method.is_none()) {
        eprintln!(
            "{} {}",
            "✗".red().bold(),
            if dry_run {
                "No terminal to ask the flash method: pass --method."
            } else {
                "Flashing asks for confirmation and needs a terminal; run it there (or use --dry-run --method …)."
            }
            .red()
        );
        return 2;
    }

    // -- Mandatory flash-method selection (no auto-detection) --
    let method = match method {
        Some(m) => m,
        None => match prompt_flash_method() {
            Some(m) => m,
            None => {
                eprintln!("{}", "Aborted by user.".yellow());
                return 1;
            }
        },
    };
    let as_mediatek = method == "mtk";
    // Snapdragon: the route follows the firmware's Android and the model
    // unless forced. Flashing ColorOS 17 through the bootloader can brick
    // the phone, so it is refused there even when asked for — except on the
    // realme GT Neo 5 family, which always takes the bootloader.
    let android = if source.is_source() {
        None
    } else {
        lfff_lib::extractor::extracted_android_version(dir)
    };
    let modem_in_fastbootd = if as_mediatek {
        false
    } else {
        let fw_model = if source.is_source() {
            None
        } else {
            lfff_lib::extractor::extracted_firmware_model(dir)
        };
        let phone_model = lfff_lib::device::adb_model(serial);
        let bootloader_model = [&fw_model, &phone_model]
            .into_iter()
            .flatten()
            .any(|m| lfff_lib::flasher::bootloader_route_model(m));
        let forced = match method {
            "snapdragon-bootloader" => Some(false),
            "snapdragon-fastbootd" => Some(true),
            _ => None,
        };
        let fastbootd = match lfff_lib::flasher::snapdragon_route(forced, android, bootloader_model)
        {
            SnapdragonRoute::Fastbootd => true,
            SnapdragonRoute::Bootloader => false,
            SnapdragonRoute::Refused(v) => {
                eprintln!(
                    "{} {}",
                    "✗".red().bold(),
                    format!("This firmware is Android {v}: flashing ColorOS {v} through the bootloader can brick the phone. Use --method snapdragon.").red()
                );
                return 1;
            }
            // No default without the version: the user picks the route.
            SnapdragonRoute::Ask if !interactive() => {
                eprintln!(
                    "{} {}",
                    "✗".red().bold(),
                    "The firmware's Android version is unknown: pass --method snapdragon-bootloader (Android 16 and older) or snapdragon-fastbootd (Android 17)."
                        .red()
                );
                return 2;
            }
            SnapdragonRoute::Ask => match prompt_route_unknown_android() {
                Some(f) => f,
                None => {
                    eprintln!("{}", "Aborted by user.".yellow());
                    return 1;
                }
            },
        };
        let version = android.map_or("unknown".to_string(), |v| v.to_string());
        let route = if fastbootd {
            "everything in fastbootd, the phone switches to the other slot"
        } else if bootloader_model && forced.is_none() {
            "the modem through the bootloader (always on realme GT Neo 5)"
        } else {
            "the modem through the bootloader"
        };
        eprintln!("  Firmware Android: {version} → {route}");
        fastbootd
    };

    // Warn on an apparent method/firmware mismatch, but respect the user's choice.
    let has_preloader = images.keys().any(|k| is_preloader(k));
    let has_xbl = images.keys().any(|k| is_xbl_abl(k));
    if !as_mediatek && has_preloader {
        eprintln!(
            "{} {}",
            "⚠".yellow().bold(),
            "preloader.img found — this firmware looks like MediaTek, but Snapdragon was selected."
                .yellow()
        );
    }
    if as_mediatek && has_xbl {
        eprintln!(
            "{} {}",
            "⚠".yellow().bold(),
            "xbl/abl images found — this firmware looks like Qualcomm, but MediaTek was selected."
                .yellow()
        );
    }

    // MediaTek: xbl/abl never exist on the device — always exclude them.
    let skip_xbl_abl = skip_xbl_abl || as_mediatek;

    let mut skip_preloader = skip_preloader;
    if as_mediatek && has_preloader {
        if dry_run {
            eprintln!(
                "{} {}",
                "⚠".yellow().bold(),
                "MediaTek firmware contains preloader.img.".yellow()
            );
            eprintln!(
                "   {}",
                "Use --skip-preloader to exclude it during actual flashing.".dimmed()
            );
        } else if !skip_preloader {
            eprintln!(
                "\n{} {}",
                "⚠".yellow().bold(),
                "Firmware contains preloader.img.".yellow()
            );
            eprintln!(
                "   {}",
                "Flashing preloader via fastboot is risky and may brick your device.".red()
            );
            eprintln!(
                "   {}\n",
                "It is recommended to skip the preloader unless you know what you are doing."
                    .dimmed()
            );
            let input = prompt(
                &format!(
                    "{}",
                    "Skip preloader? [Y/n/a] (Y=skip, n=flash preloader, a=abort)".cyan()
                ),
                "",
            );
            match input.to_lowercase().as_str() {
                "n" | "no" => {
                    eprintln!("{} {}", "→".yellow(), "Will flash preloader.".yellow());
                }
                "a" | "abort" => {
                    eprintln!("{}", "Aborted by user.".yellow());
                    return 1;
                }
                _ => {
                    eprintln!("{} {}", "→".green(), "Skipping preloader.".green());
                    skip_preloader = true;
                }
            }
        }
    }

    // -- Root: patched on this computer before the checks. Nothing is
    // flashed if it fails. --
    let rooted = match root {
        Some(fork) => {
            if !require_tools(&["adb", "curl"]) {
                eprintln!(
                    "{} {}",
                    "✗".red().bold(),
                    "Root needs adb and curl. Aborting.".red()
                );
                return 1;
            }
            match crate::handlers::root::patch(fork, &images, serial) {
                Some(p) => Some(p),
                None => return 1,
            }
        }
        None => None,
    };
    if rooted.is_some() && !dry_run && !crate::handlers::root::to_fastbootd_if_in_android(serial) {
        return 1;
    }

    let options = FlashOptions {
        dry_run,
        skip_xbl_abl,
        skip_preloader,
        as_mediatek: Some(as_mediatek),
        modem_in_fastbootd,
        // Nothing is copied from the phone here; with the modem in fastbootd
        // the session refuses a skipped partition instead.
        keep_images: Default::default(),
        skip_without_copy: false,
        skip_partitions: String::new(),
        rebuild_super: super_mode != SuperMode::Keep,
        custom_rom,
        image_overrides: rooted
            .iter()
            .map(|p| (p.partition.clone(), p.image.clone()))
            .collect(),
    };

    if !dry_run {
        // -- Pre-flash device checks (device present, unlocked, battery, cable) --
        let check = lfff_lib::device::run_pre_flash_checks(serial);
        print_check_report(&check);
        if !check.ready() {
            eprintln!(
                "{} {}",
                "✗".red().bold(),
                "Pre-flash checks failed. Aborting.".red()
            );
            return 1;
        }

        if !confirm_fastbootd_status(serial) {
            eprintln!("{}", "Aborted by user (fastbootd check).".yellow());
            return 1;
        }

        // -- Snapdragon: ARB confirmation FIRST, final confirmation AFTER --
        if !as_mediatek && !source.is_source() && !arb_gate(dir) {
            eprintln!("{}", "Aborted by user (ARB check).".yellow());
            return 1;
        }

        // -- What will be flashed: the same selection the session makes --
        let (selected, held_back) =
            lfff_lib::flasher::select_images(images.clone(), &options, source.is_source());
        let mut names: Vec<&String> = selected.keys().collect();
        names.sort();
        eprintln!(
            "\n{}",
            "── Partitions to flash ──────────────────────────────────".dimmed()
        );
        eprintln!(
            "  {} {}",
            format!("{}:", names.len()).bold(),
            names
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
        for (name, reason) in &held_back {
            eprintln!("  {}", format!("Skipping {} ({})", name, reason).yellow());
        }

        // -- Final confirmation --
        eprintln!(
            "\n{}",
            "── Final warning ────────────────────────────────────────".dimmed()
        );
        eprintln!(
            "  {}",
            "All partitions will be overwritten. This action is irreversible.".red()
        );
        if let Some(p) = &rooted {
            crate::handlers::root::print_warnings(p);
        }
        if custom_rom {
            eprintln!(
                "  {}",
                "Custom ROM, at your own risk: super is wiped and rebuilt from the ROM's layout. Both slots lose everything in super, and partitions the ROM lacks are deleted. If the flash stops halfway the phone won't boot until it is flashed again (fastboot stays available)."
                    .red()
                    .bold()
            );
        }
        eprintln!("  {}", "The device should be in fastbootd/userspace fastboot; any warning above must be accepted.".dimmed());
        let ans = prompt(
            "\n  Type FLASH to start flashing, anything else to abort",
            "",
        );
        if ans != "FLASH" {
            eprintln!("{}", "Aborted by user.".yellow());
            return 1;
        }
    }

    let cancel = Arc::new(AtomicBool::new(false));
    let on_log = |msg: String| eprintln!("{}", msg);

    // Progress bar for flash operations
    let pb = Arc::new(ProgressBar::new(0));
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{bar:40.cyan/blue}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("#>-")
            .tick_chars("⠁⠂⠄⡀⢀⠠⠐⠈ "),
    );
    let pb2 = pb.clone();
    let on_progress = move |p: FlashProgress| {
        if p.total > 0 {
            if pb2.length() == Some(0) || pb2.length().is_none() {
                pb2.set_length(p.total as u64);
            }
            pb2.set_position(p.done as u64);
            pb2.set_message(format!("{}_{}", p.partition, p.slot));
        }
        if p.done == p.total && p.total > 0 {
            pb2.finish_with_message("Done");
        }
    };

    let session = run_flash_session_with_log(
        source,
        serial,
        &options,
        cancel,
        &on_log,
        &on_progress,
        &|_, _, _| lfff_lib::flasher::FailureAction::Abort,
    );

    if dry_run {
        return 0;
    }

    print_summary(&session);

    if !session.aborted && session.failed().is_empty() {
        offer_wipe_and_reboot(&session);
        if let Some(p) = &rooted {
            crate::handlers::root::offer_manager(p, serial);
        }
        eprintln!("\n{}", "✓ Flash completed successfully".green().bold());
        0
    } else if session.aborted {
        let reason = match session.end_reason.as_deref() {
            Some("Cancelled") => "Flash cancelled by user".to_string(),
            Some("UserAborted") => "Flash aborted by user".to_string(),
            _ => session
                .abort_detail
                .clone()
                .unwrap_or_else(|| "Flash aborted".to_string()),
        };
        eprintln!("\n{}", format!("✗ {reason}").red().bold());
        1
    } else {
        eprintln!(
            "\n{}",
            "✗ Flash completed with errors — see failed partitions above"
                .red()
                .bold()
        );
        1
    }
}
