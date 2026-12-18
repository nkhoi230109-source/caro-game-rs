use std::num::NonZero;
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{
    AddAudioSource, AudioPlayer, ChannelCount, Decodable, PlaybackSettings, SampleRate, Source,
    Volume,
};
use bevy::prelude::*;

use crate::core::types::Player;
use crate::game::{ActiveGame, MoveAppliedMessage};

const SAMPLE_RATE: u32 = 44_100;
const CLACK_DURATION: f32 = 0.42;
const PEAK_LEVEL: f32 = 0.88;
const VARIANTS_PER_PLAYER: usize = 2;
const FALLBACK_LIFETIME_SECS: f32 = 1.0;

/// Plugin phát âm thanh đặt quân cờ.
pub struct GameAudioPlugin;

impl Plugin for GameAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_audio_source::<PieceClackSound>()
            .init_resource::<SoundRng>()
            .add_systems(Startup, setup_clack_assets)
            .add_systems(
                Update,
                (play_piece_place_sounds, cleanup_stale_sounds)
                    .chain()
                    .after(crate::game::GameUpdateSet),
            );
    }
}

/// Tài nguyên chứa các biến thể âm thanh cho quân X và O.
#[derive(Resource)]
struct ClackAssets {
    x: [Handle<PieceClackSound>; VARIANTS_PER_PLAYER],
    o: [Handle<PieceClackSound>; VARIANTS_PER_PLAYER],
}

/// Tiếng viên đá đặt lên bàn gỗ: tiếng "tách" sắc, các mode cộng hưởng của đá
/// và một chút cộng hưởng trầm ấm của mặt bàn.
#[derive(Asset, TypePath, Clone)]
struct PieceClackSound {
    samples: Arc<[f32]>,
    sample_rate: u32,
}

impl PieceClackSound {
    fn synthesized(seed: u64, stone_base: f32, wood_base: f32) -> Self {
        Self {
            samples: synthesize_clack(seed, stone_base, wood_base).into(),
            sample_rate: SAMPLE_RATE,
        }
    }
}

impl Decodable for PieceClackSound {
    type Decoder = ClackDecoder;

    fn decoder(&self) -> Self::Decoder {
        ClackDecoder {
            samples: Arc::clone(&self.samples),
            index: 0,
            sample_rate: self.sample_rate,
        }
    }
}

struct ClackDecoder {
    samples: Arc<[f32]>,
    index: usize,
    sample_rate: u32,
}

impl Iterator for ClackDecoder {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = *self.samples.get(self.index)?;
        self.index += 1;
        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.samples.len().saturating_sub(self.index);
        (remaining, Some(remaining))
    }
}

impl Source for ClackDecoder {
    fn current_span_len(&self) -> Option<usize> {
        if self.index >= self.samples.len() {
            Some(0)
        } else {
            Some(self.samples.len())
        }
    }

    fn channels(&self) -> ChannelCount {
        NonZero::new(1).expect("mono channel count is non-zero")
    }

    fn sample_rate(&self) -> SampleRate {
        NonZero::new(self.sample_rate).expect("sample rate is non-zero")
    }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.samples.len() as u64;
        Some(Duration::from_nanos(
            frames * 1_000_000_000 / self.sample_rate as u64,
        ))
    }
}

#[derive(Component)]
struct SoundFallbackLifetime(Timer);

fn setup_clack_assets(mut commands: Commands, mut sounds: ResMut<Assets<PieceClackSound>>) {
    // Quân X (đá đen) trầm và ấm hơn; quân O (đá trắng) trong và sáng hơn.
    let x = [
        sounds.add(PieceClackSound::synthesized(0x1111, 1950.0, 372.0)),
        sounds.add(PieceClackSound::synthesized(0x2222, 2075.0, 396.0)),
    ];
    let o = [
        sounds.add(PieceClackSound::synthesized(0x3333, 2240.0, 414.0)),
        sounds.add(PieceClackSound::synthesized(0x4444, 2385.0, 441.0)),
    ];

    commands.insert_resource(ClackAssets { x, o });
}

fn play_piece_place_sounds(
    mut applied: MessageReader<MoveAppliedMessage>,
    game: Res<ActiveGame>,
    assets: Res<ClackAssets>,
    mut rng: ResMut<SoundRng>,
    mut commands: Commands,
) {
    for msg in applied.read() {
        // Bỏ qua nếu nước đi đã bị hoàn tác ngay trong cùng khung hình.
        if game.board.get(msg.coord) != Some(msg.player) {
            continue;
        }

        let bank = match msg.player {
            Player::X => &assets.x,
            Player::O => &assets.o,
        };
        let variant = (rng.0.next_u64() as usize) % bank.len();
        let speed = 0.96 + rng.0.next_unit() * 0.08;
        let volume = 0.82 + rng.0.next_unit() * 0.14;

        commands.spawn((
            AudioPlayer(bank[variant].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(Volume::Linear(volume))
                .with_speed(speed),
            // Nếu máy không có thiết bị âm thanh, Bevy không chạy system dọn
            // playback; bộ đếm này dọn entity để tránh rò rỉ bộ nhớ.
            SoundFallbackLifetime(Timer::from_seconds(FALLBACK_LIFETIME_SECS, TimerMode::Once)),
        ));
    }
}

fn cleanup_stale_sounds(
    time: Res<Time>,
    mut commands: Commands,
    mut sounds: Query<(Entity, &mut SoundFallbackLifetime)>,
) {
    for (entity, mut lifetime) in &mut sounds {
        if lifetime.0.tick(time.delta()).just_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Resource)]
struct SoundRng(Rng);

impl Default for SoundRng {
    fn default() -> Self {
        Self(Rng::new(0x9E37_79B9_7F4A_7C15))
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn next_unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    fn bipolar(&mut self) -> f32 {
        self.next_unit() * 2.0 - 1.0
    }

    fn range(&mut self, start: f32, end: f32) -> f32 {
        start + self.next_unit() * (end - start)
    }
}

struct Mode {
    freq: f32,
    amp: f32,
    tau: f32,
    phase: f32,
}

fn lowpass_alpha(cutoff_hz: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * cutoff_hz / SAMPLE_RATE as f32).exp()
}

fn synthesize_clack(seed: u64, stone_base: f32, wood_base: f32) -> Vec<f32> {
    const STONE_RATIOS: [f32; 6] = [1.0, 1.57, 2.24, 2.96, 3.72, 4.58];
    const STONE_AMPS: [f32; 6] = [0.80, 0.66, 0.50, 0.36, 0.24, 0.14];
    const STONE_TAUS: [f32; 6] = [0.018, 0.014, 0.011, 0.008, 0.006, 0.0045];
    const WOOD_RATIOS: [f32; 4] = [0.48, 1.0, 1.72, 2.60];
    const WOOD_AMPS: [f32; 4] = [0.24, 0.36, 0.20, 0.11];
    const WOOD_TAUS: [f32; 4] = [0.052, 0.040, 0.026, 0.018];

    let mut rng = Rng::new(seed);
    let mut modes = Vec::with_capacity(STONE_RATIOS.len() + WOOD_RATIOS.len());

    for ((ratio, amp), tau) in STONE_RATIOS.into_iter().zip(STONE_AMPS).zip(STONE_TAUS) {
        modes.push(Mode {
            freq: stone_base * ratio * (1.0 + rng.bipolar() * 0.018),
            amp: amp * rng.range(0.9, 1.1),
            tau: tau * rng.range(0.9, 1.1),
            phase: rng.bipolar() * 0.5,
        });
    }
    for ((ratio, amp), tau) in WOOD_RATIOS.into_iter().zip(WOOD_AMPS).zip(WOOD_TAUS) {
        modes.push(Mode {
            freq: wood_base * ratio * (1.0 + rng.bipolar() * 0.02),
            amp: amp * rng.range(0.9, 1.1),
            tau: tau * rng.range(0.9, 1.1),
            phase: rng.bipolar() * 0.8,
        });
    }

    let alpha_8000 = lowpass_alpha(8000.0);
    let alpha_2800 = lowpass_alpha(2800.0);
    let alpha_1100 = lowpass_alpha(1100.0);
    let alpha_450 = lowpass_alpha(450.0);
    let mut lp_8000 = 0.0f32;
    let mut lp_2800 = 0.0f32;
    let mut lp_1100 = 0.0f32;
    let mut lp_450 = 0.0f32;

    let sample_count = (SAMPLE_RATE as f32 * CLACK_DURATION).round() as usize;
    let inv_sr = 1.0 / SAMPLE_RATE as f32;
    let mut samples = Vec::with_capacity(sample_count);

    for i in 0..sample_count {
        let t = i as f32 * inv_sr;
        let attack = 1.0 - (-t / 0.00012).exp();

        let mut modal = 0.0f32;
        for mode in &modes {
            modal += mode.amp
                * (std::f32::consts::TAU * mode.freq * t + mode.phase).sin()
                * (-t / mode.tau).exp();
        }

        let noise = rng.bipolar();
        lp_8000 += alpha_8000 * (noise - lp_8000);
        lp_2800 += alpha_2800 * (noise - lp_2800);
        lp_1100 += alpha_1100 * (noise - lp_1100);
        lp_450 += alpha_450 * (noise - lp_450);

        let click = (noise - lp_8000) * (-t / 0.0013).exp() * 1.8;
        let crisp = (lp_8000 - lp_450) * (-t / 0.0025).exp() * 1.5;
        let mid_noise = (lp_2800 - lp_1100) * (-t / 0.016).exp();
        let body_noise = lp_450 * (-t / 0.040).exp() * 0.55;

        samples.push((modal + click + crisp + mid_noise + body_noise) * attack);
    }

    let fade_len = (0.03 * SAMPLE_RATE as f32).round() as usize;
    let fade_start = sample_count.saturating_sub(fade_len);
    for (i, sample) in samples.iter_mut().enumerate().skip(fade_start) {
        let k = (sample_count - 1 - i) as f32 / fade_len as f32;
        *sample *= k * k;
    }

    let peak = samples.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
    if peak > 0.0 {
        let gain = PEAK_LEVEL / peak;
        for sample in &mut samples {
            *sample *= gain;
        }
    }
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_clack_is_bounded_and_audible() {
        let samples = synthesize_clack(0x1111, 1950.0, 372.0);
        let expected_len = (SAMPLE_RATE as f32 * CLACK_DURATION).round() as usize;
        assert_eq!(samples.len(), expected_len);
        assert!(samples.iter().all(|s| s.is_finite()));

        let peak = samples.iter().fold(0.0f32, |acc, &s| acc.max(s.abs()));
        assert!((peak - PEAK_LEVEL).abs() < 1e-4);

        let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
        assert!(rms > 0.02, "clack should be audible, rms = {rms}");
        assert!(samples[0].abs() < 1e-4);
        assert!(samples[samples.len() - 1].abs() < 1e-4);
    }

    #[test]
    fn clack_variants_are_distinct() {
        let a = synthesize_clack(0x1111, 1950.0, 372.0);
        let b = synthesize_clack(0x2222, 2075.0, 396.0);
        let max_diff = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max);
        assert!(max_diff > 0.05);
    }
}
