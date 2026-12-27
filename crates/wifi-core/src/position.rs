use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{SignalSample, SpotComparison, SpotMeasurement, WifiBand};

/// Menghitung skor kualitas satu lokasi (0..=100) dari kumpulan sampel.
pub fn evaluate_spot(
    id: String,
    label: String,
    duration_secs: u32,
    samples: &[SignalSample],
) -> Option<SpotMeasurement> {
    if samples.is_empty() {
        return None;
    }

    let count = samples.len() as f64;
    let rssi_values: Vec<f64> = samples.iter().map(|s| s.connection.rssi_dbm as f64).collect();
    let avg_rssi = rssi_values.iter().sum::<f64>() / count;
    let min_rssi = samples
        .iter()
        .map(|s| s.connection.rssi_dbm)
        .min()
        .unwrap_or(-100);
    let max_rssi = samples
        .iter()
        .map(|s| s.connection.rssi_dbm)
        .max()
        .unwrap_or(-100);
    let variance = rssi_values
        .iter()
        .map(|v| {
            let d = v - avg_rssi;
            d * d
        })
        .sum::<f64>()
        / count;
    let stddev = variance.sqrt();

    let avg_quality = samples
        .iter()
        .map(|s| s.connection.signal_quality_pct as f64)
        .sum::<f64>()
        / count;

    // Ambil ping dari gateway bila tersedia, jika tidak gunakan ping internet
    let ping_values: Vec<f64> = samples
        .iter()
        .filter_map(|s| {
            s.gateway_ping
                .as_ref()
                .and_then(|p| p.avg_ms)
                .or_else(|| s.internet_ping.as_ref().and_then(|p| p.avg_ms))
        })
        .collect();
    let avg_ping_ms = if ping_values.is_empty() {
        None
    } else {
        Some((ping_values.iter().sum::<f64>() / ping_values.len() as f64 * 10.0).round() / 10.0)
    };

    let loss_values: Vec<f64> = samples
        .iter()
        .filter_map(|s| {
            s.gateway_ping
                .as_ref()
                .map(|p| p.packet_loss_pct)
                .or_else(|| s.internet_ping.as_ref().map(|p| p.packet_loss_pct))
        })
        .collect();
    let packet_loss_pct = if loss_values.is_empty() {
        0.0
    } else {
        (loss_values.iter().sum::<f64>() / loss_values.len() as f64 * 10.0).round() / 10.0
    };

    let last = &samples.last()?.connection;
    let score = compute_spot_score(avg_rssi, stddev, avg_ping_ms, packet_loss_pct);
    let grade = spot_grade(score).to_string();

    let mut notes = Vec::new();
    if avg_rssi >= -55.0 {
        notes.push("Sinyal sangat kuat, cocok untuk streaming 4K & meeting stabil.".to_string());
    } else if avg_rssi >= -67.0 {
        notes.push("Sinyal baik untuk kerja harian, browsing, dan video call.".to_string());
    } else if avg_rssi >= -75.0 {
        notes.push("Sinyal mulai melemah; coba geser mendekati router atau kurangi halangan tembok.".to_string());
    } else {
        notes.push("Sinyal lemah; rawan putus-nyambung. Pertimbangkan posisi lain atau 2.4 GHz / repeater.".to_string());
    }

    if stddev >= 5.0 {
        notes.push(format!(
            "Fluktuasi sinyal cukup tinggi (±{:.1} dBm) — kemungkinan ada interferensi atau halangan bergerak.",
            stddev
        ));
    }
    if packet_loss_pct > 2.0 {
        notes.push(format!(
            "Terdeteksi packet loss sebesar {:.1}%, hindari untuk game/call penting di titik ini.",
            packet_loss_pct
        ));
    }
    if last.band == WifiBand::Band2_4GHz && avg_rssi >= -60.0 {
        notes.push("Posisi dekat dengan router: pindah ke band 5 GHz dapat meningkatkan kecepatan.".to_string());
    }

    let measured_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    Some(SpotMeasurement {
        id,
        label,
        measured_at_ms,
        duration_secs,
        sample_count: samples.len(),
        avg_rssi_dbm: (avg_rssi * 10.0).round() / 10.0,
        min_rssi_dbm: min_rssi,
        max_rssi_dbm: max_rssi,
        rssi_stddev: (stddev * 10.0).round() / 10.0,
        avg_quality_pct: (avg_quality * 10.0).round() / 10.0,
        avg_ping_ms,
        packet_loss_pct,
        band: last.band,
        channel: last.channel,
        score,
        grade,
        notes,
    })
}

/// Menghitung skor komposit 0..=100:
/// - Kekuatan RSSI: bobot 60 poin (-90 dBm = 0, -40 dBm = 60)
/// - Stabilitas (stddev kecil): bobot 15 poin
/// - Latensi (ping rendah): bobot 15 poin
/// - Keandalan (packet loss rendah): bobot 10 poin
pub fn compute_spot_score(
    avg_rssi_dbm: f64,
    rssi_stddev: f64,
    avg_ping_ms: Option<f64>,
    packet_loss_pct: f64,
) -> u32 {
    let rssi_pts = ((avg_rssi_dbm + 90.0) / 50.0).clamp(0.0, 1.0) * 60.0;
    let stability_pts = (1.0 - (rssi_stddev / 10.0)).clamp(0.0, 1.0) * 15.0;
    let ping_pts = match avg_ping_ms {
        Some(ms) if ms <= 10.0 => 15.0,
        Some(ms) => (1.0 - ((ms - 10.0) / 90.0)).clamp(0.0, 1.0) * 15.0,
        None => 10.0, // netral jika gateway tidak membalas ICMP
    };
    let loss_pts = (1.0 - (packet_loss_pct / 20.0)).clamp(0.0, 1.0) * 10.0;

    (rssi_pts + stability_pts + ping_pts + loss_pts)
        .round()
        .clamp(0.0, 100.0) as u32
}

pub fn spot_grade(score: u32) -> &'static str {
    if score >= 82 {
        "Sangat Kuat"
    } else if score >= 65 {
        "Baik"
    } else if score >= 45 {
        "Cukup"
    } else {
        "Lemah"
    }
}

/// Membandingkan daftar lokasi tersimpan dan memilih posisi terbaik.
pub fn compare_spots(mut spots: Vec<SpotMeasurement>) -> SpotComparison {
    spots.sort_by(|a, b| b.score.cmp(&a.score));
    let best_spot_id = spots.first().map(|s| s.id.clone());

    let mut advice = Vec::new();
    if let Some(best) = spots.first() {
        advice.push(format!(
            "Posisi terbaik saat ini: \"{}\" (skor {}/100, rata-rata {:.1} dBm, {}).",
            best.label, best.score, best.avg_rssi_dbm, best.grade
        ));
        if spots.len() >= 2 {
            let worst = spots.last().unwrap();
            let diff = (best.avg_rssi_dbm - worst.avg_rssi_dbm).abs();
            advice.push(format!(
                "Dibanding \"{}\", lokasi terbaik lebih kuat sekitar {:.1} dB ({} poin skor lebih tinggi).",
                worst.label,
                diff,
                best.score.saturating_sub(worst.score)
            ));
        }
        if best.score < 60 {
            advice.push(
                "Semua titik yang diukur masih di bawah skor 60. Coba ukur lebih dekat ke router, naikkan posisi router dari lantai, atau hindari sudut berlapis tembok/logam."
                    .to_string(),
            );
        }
    } else {
        advice.push(
            "Belum ada lokasi yang diukur. Tambahkan titik pertama (misalnya \"Meja Kerja\" atau \"Kamar Tidur\") lalu mulai pengukuran."
                .to_string(),
        );
    }

    SpotComparison {
        best_spot_id,
        spots,
        advice,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_stable_spot_outscores_weak_noisy_spot() {
        let strong = compute_spot_score(-48.0, 1.2, Some(4.0), 0.0);
        let weak = compute_spot_score(-78.0, 6.5, Some(55.0), 8.0);
        assert!(strong >= 80, "strong={strong}");
        assert!(weak < 40, "weak={weak}");
        assert!(strong > weak);
    }
}
