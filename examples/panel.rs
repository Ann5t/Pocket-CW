use pocketcw::Runtime;
use std::fs::{File, create_dir_all};
use std::time::Instant;
fn main() {
    let dir = "artifacts/screens";
    create_dir_all(dir).unwrap();
    let mut app = Runtime::new(390, 798, "", 1).unwrap();
    let mut clock = 0;
    for (name, w, h, keys) in [
        ("solveguess", 390, 798, "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 𝑥 □² ⇧ ( 9 EXE"),
        (
            "solverun",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 𝑥 □² ⇧ ( 9 EXE 2 EXE",
        ),
        (
            "distparams",
            390,
            798,
            "⌂ ▶ ▶ OK ▼ ▼ OK 3 6 EXE 3 5 EXE 2 EXE",
        ),
        (
            "distentry",
            320,
            480,
            "⌂ ▶ ▶ OK ▼ ▼ ▼ OK (−) 1 EXE 1 EXE 0 EXE 1",
        ),
        (
            "bounds",
            390,
            798,
            "⌂ ▼ ▶ OK ••• OK (−) 1 EXE 1 EXE 0 . 5 EXE",
        ),
        (
            "croot",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ OK OK 2 EXE 3 EXE 4 EXE EXE",
        ),
        (
            "cpolar",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ OK OK 2 EXE 3 EXE 4 EXE EXE 格式 ▼ OK",
        ),
        ("divr", 390, 798, "5 ▤ OK ▼ ▼ ▼ OK 2 EXE"),
        (
            "divrlinear",
            390,
            798,
            "☷ OK OK ▼ ▼ OK AC 5 ▤ OK ▼ ▼ ▼ OK 2 EXE",
        ),
        (
            "report1",
            390,
            798,
            "⌂ ▶ OK OK ••• ▼ OK ▲ OK AC 1 EXE 2 EXE 3 EXE 4 EXE 5 EXE 6 EXE 7 EXE 8 EXE 9 EXE 1 0 EXE ▼ ▶ ▼ 2 EXE ▼ 2 EXE 2 EXE 2 EXE 3 EXE 4 EXE 2 EXE OK OK",
        ),
        (
            "report2",
            390,
            798,
            "⌂ ▶ OK ▼ OK 1 EXE 1 . 2 EXE 1 . 5 EXE 1 . 6 EXE 1 . 9 EXE 2 . 1 EXE 2 . 4 EXE 2 . 5 EXE 2 . 7 EXE 3 EXE ▼ ▶ 1 EXE 1 . 1 EXE 1 . 2 EXE 1 . 3 EXE 1 . 4 EXE 1 . 5 EXE 1 . 6 EXE 1 . 7 EXE 1 . 8 EXE 2 EXE OK OK ︾ ︾ ︾",
        ),
        (
            "coefs",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ OK OK 1 EXE 2 EXE (−) 2 EXE",
        ),
        (
            "icoefs",
            320,
            480,
            "⌂ ▼ ▼ OK OK ▼ ▼ OK 1 EXE 2 EXE (−) 3 EXE",
        ),
        (
            "linearcoefs",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK OK ▼ OK 1 EXE (−) 1 EXE 1 EXE 2 EXE 1 EXE 1 EXE (−) 1 EXE 0 EXE (−) 1 EXE 1 EXE 1 EXE 4 EXE",
        ),
        ("ratio", 390, 798, "⌂ ▼ ▼ ▼ ▶ ▶ OK OK 3 EXE 8 EXE 1 2 EXE"),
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
        ("home-2", 390, 798, "skin ⌂ ︾ ▶"),
        ("home-small", 320, 480, "⌂ ▼ ▼"),
        ("home-en", 390, 798, "☷ ▼ OK ▼ OK ▲ OK AC ⌂"),
        ("menu-en", 390, 798, "☷ ▼ OK ▼ OK ▲ OK AC ▤"),
        ("language", 390, 798, "☷ ▼ OK ▼ OK"),
        (
            "long",
            390,
            798,
            "1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 1 0 + 1 1 + 1 2 + 1 3 + 1 4 + 1 5 + 1 6 + 1 7 + 1 8 + 1 9 + 2 0",
        ),
        (
            "long-mid",
            320,
            480,
            "1 + 2 + 3 + 4 + 5 + 6 + 7 + 8 + 9 + 1 0 + 1 1 + 1 2 + 1 3 + 1 4 + 1 5 ◀ ◀ ◀ ◀ ◀ ◀ ◀ ◀ ◀",
        ),
        ("binary", 390, 798, "⌂ ▼ ▼ ▶ ▶ OK 格式 格式 1 1 + 1 EXE"),
        (
            "manual",
            390,
            798,
            "••• ▼ OK ▼ OK AC 2 3 4 ▤₋ 6 7 8 EXE ▤ OK ▼ ▼ ▼ ▼ OK EXE",
        ),
        (
            "solver",
            390,
            798,
            "⌂ ▼ ▶ ▶ OK ▼ ▼ OK 变 ▶ 4 EXE ↶ 𝑥 □² − ⇧ 5 ▤₋ 2 ▶ ⇧ ( 0 EXE OK 1 EXE EXE",
        ),
        (
            "linear",
            390,
            798,
            "☷ OK OK ▼ ▼ OK AC 1 + 2 EXE 4 × 5 EXE 8 ÷ 2 EXE",
        ),
        (
            "linear-small",
            390,
            798,
            "☷ OK OK ▼ ▼ OK AC ☷ ▼ OK ▼ ▼ OK ▼ OK AC 1 + 2 EXE 4 × 5 EXE 8 ÷ 2 EXE",
        ),
        (
            "matans",
            390,
            798,
            "⌂ ▼ ▼ ▼ OK ••• OK OK 2 EXE 1 EXE 1 EXE 1 EXE OK ▤ OK OK ⇧ □ⁿ EXE ▼ ▶",
        ),
        (
            "vctans",
            390,
            798,
            "⌂ ▼ ▼ ▼ ▶ OK ••• OK OK 1 EXE 2 EXE OK ▤ OK OK × 2 EXE ▶",
        ),
        (
            "ineq2",
            390,
            798,
            "⌂ ▼ ▼ OK OK ▼ ▼ OK 1 EXE 2 EXE (−) 3 EXE EXE",
        ),
        (
            "ineq-linear",
            320,
            480,
            "☷ OK OK ▼ ▼ OK AC ⌂ ▼ ▼ OK OK ▼ ▼ OK 1 EXE 2 EXE (−) 3 EXE EXE",
        ),
        (
            "ineq",
            390,
            798,
            "⌂ ▼ ▼ OK ▼ ▼ OK ▼ ▼ ▼ OK 1 EXE 0 EXE (−) 2 EXE 0 EXE 1 EXE EXE",
        ),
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
