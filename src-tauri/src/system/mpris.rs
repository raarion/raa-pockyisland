//! MPRIS read-only via D-Bus (charter §10.11, izin `mpris:read`) — sumber
//! data widget Music Controller. Fase 2′ **membangun jalur baca bersama**;
//! state machine PoKo (Fase 3′) memakai modul yang sama.
//!
//! Sengaja read-only: `mpris:read` tidak mencakup kontrol pemutaran —
//! menambah kontrol butuh izin baru lewat revisi dokumen (§10.7).

use serde::Serialize;

/// Prefix bus name semua pemutar MPRIS.
const MPRIS_PREFIX: &str = "org.mpris.MediaPlayer2.";

/// Satu pemutar aktif beserta metadata yang ditampilkan widget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MprisPlayer {
    /// Bus name lengkap, mis. `org.mpris.MediaPlayer2.firefox`.
    pub bus: String,
    /// Nama ramah untuk UI: suffix setelah prefix MPRIS.
    pub player: String,
    /// `Playing` / `Paused` / `Stopped` (string MPRIS mentah).
    pub status: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: String,
}

/// Hasil satu query MPRIS: daftar pemutar + alasan bila D-Bus/MPRIS tidak
/// tersedia (tidak pernah error fatal — widget menampilkan empty state).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MprisState {
    pub available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub players: Vec<MprisPlayer>,
}

impl MprisState {
    /// State saat tidak ada sesi D-Bus / tidak ada pemutar.
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            available: false,
            reason: Some(reason.into()),
            players: Vec::new(),
        }
    }
}

/// Memilih pemutar untuk ditampilkan: yang sedang bermain, atau pertama.
pub fn pick_display_player(players: &[MprisPlayer]) -> Option<&MprisPlayer> {
    players
        .iter()
        .find(|p| p.status == "Playing")
        .or_else(|| players.first())
}

/// Mengekstrak metadata pemutar dari hasil serialisasi properti MPRIS
/// `Metadata` (a{sv}) — dipisah dari D-Bus agar teruji unit tanpa bus.
pub fn player_from_metadata(bus: &str, status: &str, meta: &serde_json::Value) -> MprisPlayer {
    let get_str = |key: &str| -> String {
        meta.get(key)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let artist = meta
        .get("xesam:artist")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    MprisPlayer {
        bus: bus.to_string(),
        player: bus.strip_prefix(MPRIS_PREFIX).unwrap_or(bus).to_string(),
        status: status.to_string(),
        title: get_str("xesam:title"),
        artist,
        album: get_str("xesam:album"),
        art_url: get_str("mpris:artUrl"),
    }
}

/// Membaca semua pemutar MPRIS dari sesi D-Bus. Blocking; error satu
/// pemutar tidak membatalkan yang lain.
pub fn query_mpris() -> MprisState {
    use zbus::blocking::Connection;

    let conn = match Connection::session() {
        Ok(c) => c,
        Err(e) => return MprisState::unavailable(format!("D-Bus sesi tidak tersedia: {e}")),
    };

    let names: Vec<String> = match zbus::blocking::fdo::DBusProxy::new(&conn) {
        Ok(proxy) => match proxy.list_names() {
            Ok(names) => names.iter().map(|n| n.to_string()).collect(),
            Err(e) => return MprisState::unavailable(format!("ListNames gagal: {e}")),
        },
        Err(e) => return MprisState::unavailable(format!("fdo DBus gagal: {e}")),
    };

    let mut players = Vec::new();
    for name in names.iter().filter(|n| n.starts_with(MPRIS_PREFIX)) {
        match read_player(&conn, name) {
            Ok(p) => players.push(p),
            Err(e) => {
                tracing::warn!("MPRIS '{name}' terlewat: {e}");
            }
        }
    }
    // yang sedang bermain selalu di depan
    players.sort_by(|a, b| {
        let playing = |p: &MprisPlayer| p.status != "Playing";
        playing(a)
            .cmp(&playing(b))
            .then_with(|| a.player.cmp(&b.player))
    });

    MprisState {
        available: true,
        reason: None,
        players,
    }
}

fn read_player(conn: &zbus::blocking::Connection, bus: &str) -> Result<MprisPlayer, String> {
    let props = zbus::blocking::Proxy::new(
        conn,
        bus,
        "/org/mpris/MediaPlayer2",
        "org.freedesktop.DBus.Properties",
    )
    .map_err(|e| e.to_string())?;

    // Get(interface, key) mengembalikan Value (variant) — urai di sini agar
    // ekstraksi murninya (player_from_metadata) teruji unit tanpa D-Bus.
    let status_value: zbus::zvariant::OwnedValue = props
        .call("Get", &("org.mpris.MediaPlayer2.Player", "PlaybackStatus"))
        .map_err(|e| format!("PlaybackStatus: {e}"))?;
    let status = status_value
        .downcast_ref::<zbus::zvariant::Str>()
        .map(|s| s.to_string())
        .unwrap_or_default();

    let metadata: zbus::zvariant::OwnedValue = props
        .call("Get", &("org.mpris.MediaPlayer2.Player", "Metadata"))
        .map_err(|e| format!("Metadata: {e}"))?;
    let meta_json = serde_json::to_value(&*metadata).unwrap_or(serde_json::Value::Null);
    Ok(player_from_metadata(bus, &status, &meta_json))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta_fixture() -> serde_json::Value {
        serde_json::json!({
            "xesam:title": "Lagu Uji",
            "xesam:artist": ["Penyanyi A", "Penyanyi B"],
            "xesam:album": "Album Uji",
            "mpris:artUrl": "file:///tmp/art.png",
            "mpris:length": 123456789,
            "mpris:trackid": "/dev/null"
        })
    }

    #[test]
    fn metadata_extraction_takes_first_artist() {
        let p = player_from_metadata("org.mpris.MediaPlayer2.firefox", "Playing", &meta_fixture());
        assert_eq!(p.player, "firefox");
        assert_eq!(p.status, "Playing");
        assert_eq!(p.title, "Lagu Uji");
        assert_eq!(p.artist, "Penyanyi A");
        assert_eq!(p.album, "Album Uji");
        assert_eq!(p.art_url, "file:///tmp/art.png");
    }

    #[test]
    fn missing_metadata_yields_empty_strings_not_crash() {
        let p = player_from_metadata(
            "org.mpris.MediaPlayer2.vlc",
            "Paused",
            &serde_json::Value::Null,
        );
        assert_eq!(p.title, "");
        assert_eq!(p.artist, "");
        assert_eq!(p.status, "Paused");
    }

    #[test]
    fn unknown_bus_still_derives_player_name() {
        let p = player_from_metadata("nama-lain", "Stopped", &serde_json::Value::Null);
        assert_eq!(p.player, "nama-lain");
    }

    #[test]
    fn display_player_prefers_playing() {
        let players = vec![
            MprisPlayer {
                bus: "org.mpris.MediaPlayer2.vlc".into(),
                player: "vlc".into(),
                status: "Paused".into(),
                title: "A".into(),
                artist: String::new(),
                album: String::new(),
                art_url: String::new(),
            },
            MprisPlayer {
                bus: "org.mpris.MediaPlayer2.firefox".into(),
                player: "firefox".into(),
                status: "Playing".into(),
                title: "B".into(),
                artist: String::new(),
                album: String::new(),
                art_url: String::new(),
            },
        ];
        assert_eq!(pick_display_player(&players).unwrap().title, "B");
        // tidak ada yang bermain → yang pertama
        let paused: Vec<MprisPlayer> = players[..1].to_vec();
        assert_eq!(pick_display_player(&paused).unwrap().title, "A");
        assert!(pick_display_player(&[]).is_none());
    }

    #[test]
    fn unavailable_state_has_reason() {
        let s = MprisState::unavailable("tanpa bus");
        assert!(!s.available);
        assert_eq!(s.reason.as_deref(), Some("tanpa bus"));
        assert!(s.players.is_empty());
    }
}
