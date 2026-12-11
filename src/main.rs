mod rtx_preflight;
use rtx_preflight::{evaluate_host, HostCaps};

fn arg_val(args: &[String], key: &str, fallback: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == key)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| fallback.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let caps = HostCaps {
        rtx_vram_gb: arg_val(&args, "--vram-gb", "12").parse().unwrap_or(12),
        pagefile_gb: arg_val(&args, "--pagefile-gb", "32").parse().unwrap_or(32),
        hags_enabled: args.iter().any(|a| a == "--hags"),
        agility_sdk: arg_val(&args, "--agility", "1.620.2"),
    };

    let notes = evaluate_host(&caps);
    if notes.is_empty() {
        println!("VODKA PC Setup: ALL GOOD | vram={}GB | pagefile={}GB | hags=ON | agility={}",
                 caps.rtx_vram_gb, caps.pagefile_gb, caps.agility_sdk);
    } else {
        for n in notes {
            println!("{}", n);
        }
    }
}
