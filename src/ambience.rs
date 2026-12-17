use bevy::prelude::*;

pub struct AmbiencePlugin;

impl Plugin for AmbiencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GullCallTimer(Timer::from_seconds(19.0, TimerMode::Repeating)))
            .add_systems(Startup, start_ambient_audio)
            .add_systems(Update, call_gulls);
    }
}

#[derive(Resource)]
struct GullCallTimer(Timer);

fn start_ambient_audio(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn((
        AudioPlayer::new(assets.load("audio/ocean.wav")),
        PlaybackSettings::LOOP,
    ));
    commands.spawn((
        AudioPlayer::new(assets.load("audio/wind.wav")),
        PlaybackSettings::LOOP,
    ));
}

fn call_gulls(
    time: Res<Time>,
    mut timer: ResMut<GullCallTimer>,
    mut commands: Commands,
    assets: Res<AssetServer>,
) {
    timer.0.tick(time.delta());
    if !timer.0.just_finished() { return; }

    let phase = (time.elapsed_secs() * 13.17).sin().abs();
    let clip = if phase > 0.66 { "audio/gull_1.wav" } else if phase > 0.33 { "audio/gull_2.wav" } else { "audio/gull_3.wav" };
    commands.spawn((
        AudioPlayer::new(assets.load(clip)),
        PlaybackSettings::DESPAWN,
    ));
}
