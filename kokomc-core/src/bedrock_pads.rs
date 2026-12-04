//! Game controllers for Bedrock on Linux: detect devices, check that the game can read them,
//! and warn about known trouble. The mcpelauncher client reads pads through the joystick
//! interface (`/dev/input/js*`), so a pad without a js node cannot work in game.

use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pad {
    pub name: String,
    pub vendor: String,
    pub product: String,
    /// e.g. js0
    pub js: Option<String>,
    pub event: Option<String>,
    pub readable: bool,
    pub notes: Vec<String>,
}

/// Parse the text of /proc/bus/input/devices. `readable` is decided by the caller's closure so
/// tests do not need real device nodes.
pub fn parse(text: &str, can_read: &dyn Fn(&str) -> bool) -> Vec<Pad> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let (mut name, mut vendor, mut product, mut handlers) =
            (String::new(), String::new(), String::new(), String::new());
        for l in block.lines() {
            if let Some(r) = l.strip_prefix("N: Name=") {
                name = r.trim_matches('"').to_string();
            } else if let Some(r) = l.strip_prefix("I: ") {
                for kv in r.split_whitespace() {
                    if let Some(v) = kv.strip_prefix("Vendor=") {
                        vendor = v.into();
                    } else if let Some(v) = kv.strip_prefix("Product=") {
                        product = v.into();
                    }
                }
            } else if let Some(r) = l.strip_prefix("H: Handlers=") {
                handlers = r.into();
            }
        }
        let words: Vec<&str> = handlers.split_whitespace().collect();
        let js = words
            .iter()
            .find(|w| w.starts_with("js"))
            .map(|s| s.to_string());
        let event = words
            .iter()
            .find(|w| w.starts_with("event"))
            .map(|s| s.to_string());
        let lname = name.to_lowercase();
        let looks_like_pad = js.is_some()
            || [
                "controller",
                "gamepad",
                "joystick",
                "xbox",
                "x-box",
                "dualshock",
                "dualsense",
                "8bitdo",
            ]
            .iter()
            .any(|k| lname.contains(k));
        // Touchpads and motion sensors of a pad share the name; skip them.
        if !looks_like_pad || lname.contains("touchpad") || lname.contains("motion sensors") {
            continue;
        }
        let readable = js
            .as_deref()
            .is_some_and(|j| can_read(&format!("/dev/input/{j}")));
        let mut notes = Vec::new();
        match &js {
            None => notes.push("no js device: the game cannot see this pad. Load the joydev module (`sudo modprobe joydev`)".to_string()),
            Some(j) if !readable => notes.push(format!("/dev/input/{j} is not readable by you. Add yourself to the input group or fix the udev rule, then log in again")),
            _ => {}
        }
        if lname.contains("dualshock")
            || lname.contains("dualsense")
            || lname.contains("wireless controller")
        {
            notes.push("PlayStation pad: use the hid-playstation driver (kernel 5.12+); if Steam is running, its Steam Input layer can grab the pad, so close Steam or turn Steam Input off for it".into());
        }
        if lname.contains("xbox") || lname.contains("x-box") {
            notes.push("Xbox pad over Bluetooth needs the xpadneo driver or a recent kernel; wired works through xpad".into());
        }
        if lname.contains("nintendo") || lname.contains("pro controller") {
            notes.push(
                "Nintendo pad: button positions are swapped (A/B, X/Y) compared with Xbox layout"
                    .into(),
            );
        }
        out.push(Pad {
            name,
            vendor,
            product,
            js,
            event,
            readable,
            notes,
        });
    }
    out
}

/// Pads connected right now.
pub fn detect() -> Vec<Pad> {
    let text = std::fs::read_to_string("/proc/bus/input/devices").unwrap_or_default();
    parse(&text, &|p| std::fs::File::open(Path::new(p)).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "I: Bus=0003 Vendor=054c Product=0ce6 Version=8111\nN: Name=\"Sony Interactive Entertainment DualSense Wireless Controller\"\nH: Handlers=event21 js0 \n\nI: Bus=0003 Vendor=054c Product=0ce6 Version=8111\nN: Name=\"Sony Interactive Entertainment DualSense Wireless Controller Touchpad\"\nH: Handlers=mouse2 event22 \n\nI: Bus=0011 Vendor=0001 Product=0001 Version=ab41\nN: Name=\"AT Translated Set 2 keyboard\"\nH: Handlers=sysrq kbd event3 \n\nI: Bus=0003 Vendor=045e Product=028e Version=0110\nN: Name=\"Microsoft X-Box 360 pad\"\nH: Handlers=event9 \n";

    #[test]
    fn finds_pads_skips_keyboards_and_touchpads() {
        let pads = parse(SAMPLE, &|p| p.ends_with("js0"));
        assert_eq!(pads.len(), 2);
        assert_eq!(pads[0].js.as_deref(), Some("js0"));
        assert!(pads[0].readable);
        assert!(pads[0].notes.iter().any(|n| n.contains("Steam Input")));
        assert_eq!(pads[1].js, None);
        assert!(pads[1].notes.iter().any(|n| n.contains("joydev")));
    }

    #[test]
    fn unreadable_js_node_gets_a_fix() {
        let pads = parse(SAMPLE, &|_| false);
        assert!(!pads[0].readable);
        assert!(pads[0].notes.iter().any(|n| n.contains("input group")));
    }

    #[test]
    fn empty_input_is_empty() {
        assert!(parse("", &|_| true).is_empty());
    }
}
