#[derive(Debug)]
pub struct HostCaps {
    pub rtx_vram_gb: u32,
    pub pagefile_gb: u32,
    pub hags_enabled: bool,
    pub agility_sdk: String,
}

pub fn evaluate_host(c: &HostCaps) -> Vec<String> {
    let mut notes = Vec::new();
    if c.rtx_vram_gb < 8 {
        notes.push("FAIL: Minimum 8GB NVIDIA RTX GPU required (SM 6.6 + Tier 3 binding)".into());
    }
    if c.pagefile_gb < 24 {
        notes.push(format!("WARN: Pagefile {}GB below recommended 32GB custom pool", c.pagefile_gb));
    }
    if !c.hags_enabled {
        notes.push("WARN: Hardware-accelerated GPU scheduling off (required for DLSS FG)".into());
    }
    if c.agility_sdk != "1.620.2" {
        notes.push(format!("WARN: Expected D3D12 Agility SDK 1.620.2, got {}", c.agility_sdk));
    }
    notes
}
