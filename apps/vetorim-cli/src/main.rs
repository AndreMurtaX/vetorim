use vetorim_format::Scene;
fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, path] if cmd == "check" => {
            let s = Scene::read(path)?.compile(vetorim_compiler::compile)?;
            println!("OK: {} objetos", s.objects.len());
            Ok(())
        }
        [cmd, path, out] if cmd == "build" => {
            Scene::read(path)?
                .compile(vetorim_compiler::compile)?
                .save_new(out)?;
            println!("Criado {out}");
            Ok(())
        }
        _ => Err("Uso: vetorim-cli check cena.json | build cena.json cena.vplay".into()),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
