use serde_json::{json, Value};
use windowseat::presets::{Camera, Landscape, Mode, Region};

fn entries(mut presets: Vec<(u32, &'static str, String)>) -> Vec<Value> {
    presets.sort_by_key(|entry| entry.0);
    presets
        .into_iter()
        .enumerate()
        .map(|(index, (id, label, name))| {
            assert_eq!(index as u32, id, "duplicate or missing browser ID");
            assert!(!label.trim().is_empty(), "missing display label");
            json!({"id":id, "name":name, "label":label})
        })
        .collect()
}

fn main() {
    let regions = Region::ALL
        .iter()
        .map(|x| (x.id(), x.label(), x.to_string()))
        .collect();
    let cameras = Camera::ALL
        .iter()
        .map(|x| (x.id(), x.label(), x.to_string()))
        .collect();
    let modes = Mode::ALL
        .iter()
        .map(|x| (x.id(), x.label(), x.to_string()))
        .collect();
    let landscapes = Landscape::ALL
        .iter()
        .map(|x| (x.id(), x.label(), x.to_string()))
        .collect();
    println!(
        "{}",
        json!({"mode":entries(modes),"landscape":entries(landscapes),"region":entries(regions),"camera":entries(cameras)})
    );
}
