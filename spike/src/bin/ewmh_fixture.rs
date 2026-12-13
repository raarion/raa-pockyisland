//! EWMH fixture — a deliberately minimal, *fake* EWMH "window manager" used to
//! prove that `raa-phase0-probe` behaves correctly against a controlled
//! environment. It is a test double, not a product component.
//!
//! It does exactly four things, all of which the probe must be able to see:
//!   1. claims the `_NET_WM_CM_S0` selection   → exercises V-03 (compositor)
//!   2. publishes `_NET_SUPPORTED` with the atoms the Dock needs → V-04
//!   3. creates one normal window and lists it in `_NET_CLIENT_LIST` → V-05
//!   4. marks that window `_NET_WM_STATE_FULLSCREEN` → V-06
//!
//! Usage: ewmh-fixture [seconds]     (default 20)

use std::time::{Duration, Instant};

use x11rb::connection::{Connection, RequestConnection};
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt as XprotoExt, CreateWindowAux, EventMask, PropMode, WindowClass,
};
use x11rb::wrapper::ConnectionExt as WrapperExt;

const SUPPORTED: [&str; 12] = [
    "_NET_SUPPORTED",
    "_NET_CLIENT_LIST",
    "_NET_CLIENT_LIST_STACKING",
    "_NET_ACTIVE_WINDOW",
    "_NET_WM_STATE",
    "_NET_WM_STATE_FULLSCREEN",
    "_NET_CURRENT_DESKTOP",
    "_NET_NUMBER_OF_DESKTOPS",
    "_NET_WM_ICON",
    "_NET_WM_WINDOW_TYPE_DOCK",
    "_NET_WM_NAME",
    "_NET_WM_PID",
];

fn main() {
    let secs: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);

    let (conn, screen_num) = x11rb::connect(None).expect("fixture needs an X display");
    let screen = &conn.setup().roots[screen_num];
    let root = screen.root;

    // 1. Claim the compositor selection so V-03 has something to detect.
    let cm = intern(&conn, "_NET_WM_CM_S0");
    conn.set_selection_owner(root, cm, x11rb::CURRENT_TIME)
        .expect("set_selection_owner")
        .check()
        .expect("claim _NET_WM_CM_S0");

    // 2. Advertise the supported atom list the Dock depends on.
    let atoms: Vec<u32> = SUPPORTED.iter().map(|n| intern(&conn, n)).collect();
    let supported = intern(&conn, "_NET_SUPPORTED");
    conn.change_property32(PropMode::REPLACE, root, supported, AtomEnum::ATOM, &atoms)
        .expect("set _NET_SUPPORTED")
        .check()
        .expect("check _NET_SUPPORTED");

    // 3. One window, listed as a client.
    let win = conn.generate_id().expect("generate_id");
    conn.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT,
        win,
        root,
        0,
        0,
        800,
        600,
        0,
        WindowClass::INPUT_OUTPUT,
        x11rb::COPY_FROM_PARENT,
        &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
    )
    .expect("create_window")
    .check()
    .expect("check create_window");

    let wm_name = intern(&conn, "_NET_WM_NAME");
    let utf8 = intern(&conn, "UTF8_STRING");
    let _ = conn.change_property8(
        PropMode::REPLACE,
        win,
        wm_name,
        utf8,
        b"Fixture Fullscreen Window",
    );
    let _ = conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_NAME,
        AtomEnum::STRING,
        b"Fixture Fullscreen Window",
    );

    let client_list = intern(&conn, "_NET_CLIENT_LIST");
    conn.change_property32(
        PropMode::REPLACE,
        root,
        client_list,
        AtomEnum::WINDOW,
        &[win],
    )
    .expect("set _NET_CLIENT_LIST")
    .check()
    .expect("check _NET_CLIENT_LIST");

    // 4. Mark it fullscreen → the probe must count it and the product must hide
    //    Island/Dock (decision D-08).
    let wm_state = intern(&conn, "_NET_WM_STATE");
    let fullscreen = intern(&conn, "_NET_WM_STATE_FULLSCREEN");
    conn.change_property32(
        PropMode::REPLACE,
        win,
        wm_state,
        AtomEnum::ATOM,
        &[fullscreen],
    )
    .expect("set _NET_WM_STATE")
    .check()
    .expect("check _NET_WM_STATE");

    // Baseline desktop metadata.
    let cur_desktop = intern(&conn, "_NET_CURRENT_DESKTOP");
    let desk_count = intern(&conn, "_NET_NUMBER_OF_DESKTOPS");
    let _ = conn
        .change_property32(
            PropMode::REPLACE,
            root,
            cur_desktop,
            AtomEnum::CARDINAL,
            &[0],
        )
        .map(|c| c.check());
    let _ = conn
        .change_property32(
            PropMode::REPLACE,
            root,
            desk_count,
            AtomEnum::CARDINAL,
            &[4],
        )
        .map(|c| c.check());

    conn.flush().expect("flush");
    eprintln!(
        "[fixture] EWMH fixture ready on DISPLAY={} for {secs}s",
        std::env::var("DISPLAY").unwrap_or_default()
    );

    // Stay alive so the probe can observe a stable environment.
    let deadline = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < deadline {
        // Drain any events so the connection stays healthy.
        let _ = conn.poll_for_event();
        std::thread::sleep(Duration::from_millis(50));
    }

    // Tidy up: withdraw the client list and the compositor claim.
    let _ = conn
        .change_property32(PropMode::REPLACE, root, client_list, AtomEnum::WINDOW, &[])
        .map(|c| c.check());
    let _ = conn
        .set_selection_owner(x11rb::NONE, cm, x11rb::CURRENT_TIME)
        .map(|c| c.check());
    let _ = conn.flush();
    eprintln!("[fixture] exited cleanly");
}

fn intern(conn: &impl RequestConnection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes())
        .expect("intern_atom")
        .reply()
        .expect("atom reply")
        .atom
}
