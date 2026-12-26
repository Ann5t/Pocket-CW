use pocketcw::Runtime;
use std::fs::{File, create_dir_all};
use std::time::Instant;
fn main() {
    let dir = "artifacts/screens";
    create_dir_all(dir).unwrap();
    let mut app = Runtime::new(390, 798, "", 1).unwrap();
    let mut clock = 0;
    for (name, w, h, keys) in [
        ("light", 390, 798, "1 ▤₋ 2 ▶ + 1 ▤₋ 3 EXE"),
        (
            "surd",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 2 EXE (−) 2 EXE EXE",
        ),
        ("surd-pair", 360, 690, "1 ÷ 2 + √ 3 ▶ ÷ 2 EXE"),
        ("complex", 390, 798, "⌂ ▼ ▼ ▶ OK 2 ⇧ 8 4 5 EXE"),
        (
            "narrow",
            320,
            568,
            "9 9 9 9 9 ×10ⁿ (−) 4 ▶ + √ 2 ▶ × √ 3 ▶ + sin 3 0 )",
        ),
        ("formula", 390, 824, "skin ▤₋ √ 2 ▶ + 1 ▼ √ 3 ▶ − 1 EXE"),
        ("dark", 390, 798, "skin ⇧ × 𝑥 □² ▼ 0 ▲ 3 EXE"),
        ("home", 390, 798, "⌂ ▼ ▶ ▶"),
        ("small", 320, 480, "▤₋ 1 ▼ ▤₋ 2 ▼ 3 EXE"),
        ("landscape", 844, 390, "skin sin 3 0 ) + √ 9 ▶ + 2 EXE"),
        (
            "sheet",
            390,
            798,
            "⌂ ▼ OK 7 EXE 8 EXE ▲ ▲ ▶ ⇧ ( ⇧ 4 1 + 7 EXE ▲",
        ),
        ("choices", 390, 798, "☷ OK"),
        ("editing", 390, 798, "⇧ × 𝑥 □² ▼ 0 ▲ 3"),
        (
            "quadratic",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 1 ×10ⁿ 9 EXE 1 EXE EXE",
        ),
        ("error", 390, 798, "1 ÷ 0 EXE"),
        ("portrait", 780, 1472, "√ 8 ▶ ÷ 2 EXE"),
    ] {
        app.restore("", 1);
        app.resize(w, h);
        app.render();
        let start = Instant::now();
        for k in keys.split_whitespace() {
            let (x, y) = app.surface.layout.hit(k).unwrap().center();
            clock += 80;
            app.pointer(0, x, y, clock);
            app.pointer(1, x, y, clock + 20);
            while app.busy() {
                std::thread::sleep(std::time::Duration::from_millis(2));
                clock += 2;
                app.tick(clock)
            }
            app.render();
        }
        clock += 200;
        app.tick(clock);
        println!("{name}: {} {:?}", app.summary(), start.elapsed());
        let mut enc = png::Encoder::new(File::create(format!("{dir}/{name}.png")).unwrap(), w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.write_header()
            .unwrap()
            .write_image_data(app.render())
            .unwrap();
    }
}
