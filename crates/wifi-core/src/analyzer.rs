use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::{BandAnalysis, ChannelReport, ChannelScore, WifiBand, WifiNetwork};

/// Bobot kekuatan sinyal AP terhadap interferensi (0.0 .. ~1.0).
fn rssi_weight(rssi_dbm: i32) -> f64 {
    // -30 dBm => ~1.0, -90 dBm => ~0.05
    let normalized = ((rssi_dbm + 95) as f64 / 65.0).clamp(0.05, 1.0);
    normalized * normalized
}

/// Menghitung faktor overlap antar channel.
/// Di 2.4 GHz, jarak 0 = 1.0, jarak 1 = 0.78, jarak 2 = 0.56, jarak 3 = 0.34, jarak 4 = 0.14.
/// Di 5 GHz, channel dianggap non-overlapping bila berbeda nomor (lebar standar 20 MHz).
fn overlap_factor(band: WifiBand, target_ch: u32, ap_ch: u32) -> f64 {
    let diff = target_ch.abs_diff(ap_ch);
    match band {
        WifiBand::Band2_4GHz => match diff {
            0 => 1.0,
            1 => 0.78,
            2 => 0.56,
            3 => 0.34,
            4 => 0.14,
            _ => 0.0,
        },
        WifiBand::Band5GHz | WifiBand::Band6GHz => {
            if diff == 0 {
                1.0
            } else {
                0.0
            }
        }
        WifiBand::Unknown => 0.0,
    }
}

fn score_rating(interference: f64) -> String {
    if interference < 20.0 {
        "Sangat Baik".to_string()
    } else if interference < 45.0 {
        "Baik".to_string()
    } else if interference < 70.0 {
        "Cukup".to_string()
    } else {
        "Padat".to_string()
    }
}

pub fn analyze_band(
    networks: &[WifiNetwork],
    band: WifiBand,
    current_channel: Option<u32>,
) -> BandAnalysis {
    let band_aps: Vec<&WifiNetwork> = networks
        .iter()
        .filter(|n| n.band == band && n.channel > 0)
        .collect();

    let candidate_channels: Vec<u32> = match band {
        WifiBand::Band2_4GHz => (1..=11).collect(),
        WifiBand::Band5GHz => {
            let mut set: BTreeSet<u32> = [36, 40, 44, 48, 149, 153, 157, 161, 165]
                .into_iter()
                .collect();
            for ap in &band_aps {
                set.insert(ap.channel);
            }
            if let Some(cur) = current_channel {
                set.insert(cur);
            }
            set.into_iter().collect()
        }
        _ => Vec::new(),
    };

    let mut scores = Vec::with_capacity(candidate_channels.len());
    for ch in candidate_channels {
        let mut raw_interference = 0.0;
        let mut ap_count = 0usize;
        let mut overlapping_count = 0usize;
        let mut strongest_rssi: Option<i32> = None;

        for ap in &band_aps {
            // Jangan hitung jaringan yang sedang kita pakai sebagai "gangguan luar"
            // bila ingin rekomendasi objektif, namun tetap catat jumlah AP-nya.
            if ap.channel == ch {
                ap_count += 1;
                strongest_rssi = Some(
                    strongest_rssi
                        .map(|r| r.max(ap.rssi_dbm))
                        .unwrap_or(ap.rssi_dbm),
                );
            }
            let factor = overlap_factor(band, ch, ap.channel);
            if factor > 0.0 {
                if ap.channel != ch {
                    overlapping_count += 1;
                }
                if !ap.is_connected {
                    raw_interference += rssi_weight(ap.rssi_dbm) * factor * 38.0;
                }
            }
        }

        let interference_score = (raw_interference.min(100.0) * 10.0).round() / 10.0;
        let is_recommended_standard =
            band == WifiBand::Band2_4GHz && matches!(ch, 1 | 6 | 11);

        scores.push(ChannelScore {
            channel: ch,
            band,
            ap_count,
            overlapping_count,
            interference_score,
            strongest_rssi_dbm: strongest_rssi,
            is_recommended_standard,
            rating: score_rating(interference_score),
        });
    }

    // Untuk 2.4 GHz, utamakan rekomendasi channel standar non-overlapping (1, 6, 11).
    let best = if band == WifiBand::Band2_4GHz {
        scores
            .iter()
            .filter(|s| s.is_recommended_standard)
            .min_by(|a, b| {
                a.interference_score
                    .partial_cmp(&b.interference_score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    } else {
        scores.iter().min_by(|a, b| {
            a.interference_score
                .partial_cmp(&b.interference_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    };

    let best_channel = best.map(|b| b.channel);
    let best_interference = best.map(|b| b.interference_score);
    let current_interference = current_channel.and_then(|cur| {
        scores
            .iter()
            .find(|s| s.channel == cur)
            .map(|s| s.interference_score)
    });

    let recommendation = build_band_recommendation(
        band,
        band_aps.len(),
        current_channel,
        current_interference,
        best_channel,
        best_interference,
    );

    BandAnalysis {
        band,
        total_aps: band_aps.len(),
        current_channel,
        best_channel,
        current_interference,
        best_interference,
        channels: scores,
        recommendation,
    }
}

fn build_band_recommendation(
    band: WifiBand,
    total_aps: usize,
    current_ch: Option<u32>,
    current_int: Option<f64>,
    best_ch: Option<u32>,
    best_int: Option<f64>,
) -> String {
    if total_aps == 0 {
        return format!(
            "Belum ada AP lain terdeteksi di {}. Band ini terlihat sangat sepi.",
            band.label()
        );
    }

    match (current_ch, current_int, best_ch, best_int) {
        (Some(cur), Some(c_int), Some(best), Some(b_int)) => {
            if cur == best {
                format!(
                    "Channel {} yang kamu pakai sudah optimal (interferensi {:.1}/100).",
                    cur, c_int
                )
            } else if c_int - b_int >= 12.0 {
                format!(
                    "Disarankan pindah dari channel {} (interferensi {:.1}) ke channel {} (interferensi {:.1}) agar gangguan berkurang.",
                    cur, c_int, best, b_int
                )
            } else {
                format!(
                    "Channel {} cukup baik (interferensi {:.1}). Alternatif paling sepi: channel {} ({:.1}).",
                    cur, c_int, best, b_int
                )
            }
        }
        (None, None, Some(best), Some(b_int)) => {
            format!(
                "Channel paling sepi di {} saat ini adalah channel {} (interferensi {:.1}/100).",
                band.label(),
                best,
                b_int
            )
        }
        _ => format!("Analisis {} selesai ({} AP terdeteksi).", band.label(), total_aps),
    }
}

/// Menghasilkan laporan lengkap scan channel + saran umum.
pub fn build_channel_report(
    networks: Vec<WifiNetwork>,
    current_band: Option<WifiBand>,
    current_channel: Option<u32>,
    warning: Option<String>,
) -> ChannelReport {
    let cur_2_4 = if current_band == Some(WifiBand::Band2_4GHz) {
        current_channel
    } else {
        None
    };
    let cur_5 = if current_band == Some(WifiBand::Band5GHz) {
        current_channel
    } else {
        None
    };

    let band_2_4 = analyze_band(&networks, WifiBand::Band2_4GHz, cur_2_4);
    let band_5 = analyze_band(&networks, WifiBand::Band5GHz, cur_5);

    let mut overall_advice = Vec::new();
    if let Some(w) = &warning {
        overall_advice.push(w.clone());
    }
    if current_band == Some(WifiBand::Band2_4GHz) && band_5.total_aps <= 2 {
        overall_advice.push(
            "Kamu sedang terhubung ke 2.4 GHz. Jika perangkat dan router mendukung 5 GHz, pindah ke 5 GHz biasanya memberi kecepatan lebih tinggi dan interferensi jauh lebih rendah."
                .to_string(),
        );
    }
    if band_2_4.total_aps >= 4 {
        if let Some(best) = band_2_4.best_channel {
            overall_advice.push(format!(
                "Band 2.4 GHz cukup ramai ({} AP). Di router, pilih channel non-overlapping {} (lebar 20 MHz).",
                band_2_4.total_aps, best
            ));
        }
    }
    if let (Some(cur), Some(best)) = (band_5.current_channel, band_5.best_channel) {
        if cur != best {
            overall_advice.push(format!(
                "Di 5 GHz, channel {} memiliki kepadatan paling rendah dibanding channel aktif {}.",
                best, cur
            ));
        }
    }
    if overall_advice.is_empty() {
        overall_advice.push("Lingkungan channel Wi-Fi terlihat bersih dan stabil.".to_string());
    }

    let scanned_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    ChannelReport {
        scanned_at_ms,
        networks,
        band_2_4,
        band_5,
        overall_advice,
        warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::rssi_to_quality;

    fn make_ap(ssid: &str, ch: u32, rssi: i32, band: WifiBand, connected: bool) -> WifiNetwork {
        WifiNetwork {
            ssid: ssid.to_string(),
            bssid: format!("00:11:22:33:44:{ch:02X}"),
            rssi_dbm: rssi,
            signal_quality_pct: rssi_to_quality(rssi),
            channel: ch,
            freq_mhz: if band == WifiBand::Band2_4GHz {
                2407 + ch * 5
            } else {
                5000 + ch * 5
            },
            band,
            phy_type: "802.11n".to_string(),
            is_connected: connected,
        }
    }

    #[test]
    fn prefers_least_congested_standard_channel_2_4ghz() {
        let nets = vec![
            make_ap("Crowded1", 6, -45, WifiBand::Band2_4GHz, false),
            make_ap("Crowded2", 5, -50, WifiBand::Band2_4GHz, false),
            make_ap("Crowded3", 7, -55, WifiBand::Band2_4GHz, false),
            make_ap("Mild1", 1, -72, WifiBand::Band2_4GHz, false),
        ];

        let analysis = analyze_band(&nets, WifiBand::Band2_4GHz, Some(6));
        assert_eq!(analysis.best_channel, Some(11));
        assert!(analysis.current_interference.unwrap() > analysis.best_interference.unwrap());
    }

    #[test]
    fn five_ghz_ignores_adjacent_channel_overlap() {
        let nets = vec![
            make_ap("AP149", 149, -45, WifiBand::Band5GHz, false),
            make_ap("AP153", 153, -50, WifiBand::Band5GHz, false),
        ];

        let analysis = analyze_band(&nets, WifiBand::Band5GHz, Some(149));
        let ch157 = analysis.channels.iter().find(|c| c.channel == 157).unwrap();
        assert_eq!(ch157.interference_score, 0.0);
        assert_eq!(ch157.overlapping_count, 0);
    }
}
