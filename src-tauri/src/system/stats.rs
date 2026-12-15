//! Statistik sistem untuk widget System Monitor (charter §10.11, izin
//! `system:read`). Snapshot ringan: CPU agregat + RAM terpakai/total.
//! Widget lain tidak bisa memanggil ini tanpa izin (ipc::widget_permits).

use serde::Serialize;

/// Snapshot CPU/RAM satu titik waktu.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SystemStats {
    /// Persentase beban CPU agregat, 0..=100.
    pub cpu_percent: f32,
    /// RAM terpakai, MiB.
    pub ram_used_mb: f64,
    /// Total RAM, MiB.
    pub ram_total_mb: f64,
}

/// Memangkas persen ke rentang valid (input tidak tepercaya → selalu aman).
pub fn clamp_percent(p: f32) -> f32 {
    if !p.is_finite() {
        return 0.0;
    }
    p.clamp(0.0, 100.0)
}

/// Konversi byte ke MiB (dua desimal).
pub fn to_mb(bytes: u64) -> f64 {
    (bytes as f64 / (1024.0 * 1024.0) * 100.0).round() / 100.0
}

/// Merefresh `sys` lalu mengambil snapshot. CPU agregat `sysinfo` butuh dua
/// siklus refresh agar berarti — host memanggil [`prime`] sekali di startup,
/// widget mem-poll setiap beberapa detik.
pub fn refresh(sys: &mut sysinfo::System) -> SystemStats {
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    SystemStats {
        cpu_percent: clamp_percent(sys.global_cpu_usage()),
        ram_used_mb: to_mb(sys.used_memory()),
        ram_total_mb: to_mb(sys.total_memory()),
    }
}

/// Warm-up pertama (nilai CPU pertama selalu 0 di sysinfo).
pub fn prime(sys: &mut sysinfo::System) {
    sys.refresh_cpu_usage();
    sys.refresh_memory();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_clamps_out_of_range_and_nan() {
        assert_eq!(clamp_percent(0.0), 0.0);
        assert_eq!(clamp_percent(64.5), 64.5);
        assert_eq!(clamp_percent(120.0), 100.0);
        assert_eq!(clamp_percent(-3.0), 0.0);
        assert_eq!(clamp_percent(f32::NAN), 0.0);
        assert_eq!(clamp_percent(f32::INFINITY), 0.0);
    }

    #[test]
    fn mb_conversion_is_exact_for_powers_of_two() {
        assert_eq!(to_mb(1024 * 1024), 1.0);
        assert_eq!(to_mb(0), 0.0);
        let gib = to_mb(1024 * 1024 * 1024);
        assert!((gib - 1024.0).abs() < 0.01, "{gib}");
    }

    #[test]
    fn live_refresh_yields_sane_values() {
        let mut sys = sysinfo::System::new();
        prime(&mut sys);
        let stats = refresh(&mut sys);
        assert!((0.0..=100.0).contains(&stats.cpu_percent));
        assert!(stats.ram_total_mb > 0.0, "total RAM harus terbaca");
        assert!(stats.ram_used_mb > 0.0);
        assert!(stats.ram_used_mb <= stats.ram_total_mb + 0.01);
    }
}
