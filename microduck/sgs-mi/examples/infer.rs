//! Binary replay: infer MODEL.img OUTPUT_DIRECTORY INPUT0.bin [INPUT1.bin ...]
//! Files contain dense little-endian elements in descriptor order; output files use the same
//! encoding and exclude SDK row padding. No normalization or dequantization is performed.
use sgs_mi::{ElementType, Model, TensorView};
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let model_path = args
        .next()
        .ok_or("usage: infer MODEL.img OUTPUT_DIR INPUT0.bin ...")?;
    let directory = PathBuf::from(args.next().ok_or("missing output directory")?);
    let paths: Vec<_> = args.collect();
    let mut model = Model::open(model_path)?;
    if paths.len() != model.inputs().len() {
        return Err("input file count does not match model".into());
    }
    for (i, path) in paths.iter().enumerate() {
        let bytes = std::fs::read(path)?;
        let desc = &model.inputs()[i];
        if bytes.len() != desc.logical_bytes() {
            return Err(format!(
                "wrong size for {}: expected {} bytes",
                desc.name,
                desc.logical_bytes()
            )
            .into());
        }
        macro_rules! write {
            ($t:ty) => {{
                let values: Vec<$t> = bytes
                    .chunks_exact(size_of::<$t>())
                    .map(|chunk| <$t>::from_le_bytes(chunk.try_into().unwrap()))
                    .collect();
                model.write_input(i, &values)?;
            }};
        }
        match desc.element_type {
            ElementType::F32 => write!(f32),
            ElementType::I16 => write!(i16),
            ElementType::I32 => write!(i32),
            ElementType::U16 => write!(u16),
            ElementType::I8 => write!(i8),
            ElementType::U8 => write!(u8),
        }
    }
    std::fs::create_dir_all(&directory)?;
    let count = model.outputs().len();
    let out = model.run()?;
    for i in 0..count {
        let tensor = out.tensor(i)?;
        let bytes = encode(&tensor)?;
        let path = directory.join(format!("output-{i}.bin"));
        std::fs::write(&path, bytes)?;
        println!("{}: {:?}", path.display(), tensor.desc);
    }
    out.finish()?;
    model.close()?;
    Ok(())
}
fn encode(tensor: &TensorView<'_>) -> sgs_mi::Result<Vec<u8>> {
    macro_rules! read {
        ($t:ty) => {
            tensor
                .to_vec::<$t>()?
                .iter()
                .flat_map(|v| v.to_le_bytes())
                .collect()
        };
    }
    Ok(match tensor.desc.element_type {
        ElementType::F32 => read!(f32),
        ElementType::I16 => read!(i16),
        ElementType::I32 => read!(i32),
        ElementType::U16 => read!(u16),
        ElementType::I8 => read!(i8),
        ElementType::U8 => read!(u8),
    })
}
