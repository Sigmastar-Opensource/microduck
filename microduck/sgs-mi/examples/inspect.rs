fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("usage: inspect MODEL.img")?;
    let model = sgs_mi::Model::open(path)?;
    for (kind, descs) in [("input", model.inputs()), ("output", model.outputs())] {
        for (index, d) in descs.iter().enumerate() {
            println!("{kind}[{index}]: {d:#?}");
        }
    }
    model.close()?;
    Ok(())
}
