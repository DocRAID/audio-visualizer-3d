mod audio_analyzer;
mod render;
use bevy::prelude::*;
use crossbeam_channel::{unbounded, Receiver};
use crate::audio_analyzer::start_audio_thread;
use crate::render::{update_scene, setup_scene, FeaturePoint};
#[derive(Resource)]
struct FeatureReceiver(Receiver<FeaturePoint>);
fn main() {
    let (tx, rx) = unbounded();
    start_audio_thread(tx);

    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(FeatureReceiver(rx))
        .add_systems(Startup, setup_scene)
        .add_systems(Update, update_scene)
        .run();
}

