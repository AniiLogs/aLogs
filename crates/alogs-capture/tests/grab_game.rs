//! One picture of the game window from aLogs' shared capture (the app must be running), for measuring a screen:
//! `ALOGS_GRAB_TO=<dir> cargo test -p alogs-capture --test grab_game -- --ignored --nocapture` (takes 5 pictures, 2 s
//! apart). Local use only: the pictures are the player's screen, never committed.
#[test]
#[ignore]
fn grab_game_window() {
    let Some(dir) = std::env::var_os("ALOGS_GRAB_TO") else { return };
    let hwnd = alogs_capture::win::find_window("Aniimo").expect("the game window");
    let mut cap = alogs_capture::shared::SharedCapture::new(3);
    let mut saved = 0;
    for i in 0..60 {
        if let Some(im) = cap.read(hwnd, None) {
            let path = std::path::Path::new(&dir).join(format!("game_{saved}.png"));
            im.save_png(&path).unwrap();
            println!("saved {} ({}x{})", path.display(), im.width, im.height);
            saved += 1;
            if saved == 5 { break; }
            std::thread::sleep(std::time::Duration::from_secs(2));
        } else if i % 10 == 0 {
            println!("no picture yet");
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
    }
}
