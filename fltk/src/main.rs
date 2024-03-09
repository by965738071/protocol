use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::option::Option::Some;
use std::path::Path;

use std::env;
use walkdir::{DirEntry, WalkDir};
use zip::write::FileOptions;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let current_dir = env::current_dir().unwrap();
    println!("current_dir = {:?}", current_dir);
    let mut subd = String::new();
    let mut new_file_name = String::new();
    for entry in WalkDir::new(current_dir) {
        let entry = entry?;
        if entry.file_type().is_file() && entry.file_name().to_str().unwrap().ends_with(".docx") {
            println!("{}", entry.path().display());
            let sub_d = entry.path().to_str().unwrap().split('.').next().unwrap();
            subd = sub_d.to_string();
            new_file_name = entry.file_name().to_str().unwrap().to_string();
            let _ = std::fs::create_dir(sub_d);
            extra(entry.path(), Path::new(sub_d));

            let file_str = std::fs::read_to_string(sub_d.to_string() + "\\word\\document.xml")?;
            std::fs::remove_file(sub_d.to_string() + "\\word\\document.xml")?;
            let a = file_str
                .replace("</w:t><w:br/><w:t>", "</w:t></w:r></w:p><w:p><w:r><w:t>")
                .replace("</w:t><w:t>", "</w:t></w:r></w:p><w:p><w:r><w:t>");
            std::fs::write(sub_d.to_string() + "\\word\\document.xml", a)?;
            //开始压缩文件
            let new_zip_path = subd.to_string() + "\\" + &new_file_name;
            println!("压缩的资源文件在{:?}   ----- {:?}", subd, new_zip_path);
            compress_dir(Path::new(&subd), Path::new(&new_zip_path))?;
            //删除解压后的文件

            std::fs::remove_dir_all(subd.clone()+"\\_rels")?;
            std::fs::remove_dir_all(subd.clone()+"\\customXml")?;
            std::fs::remove_dir_all(subd.clone()+"\\docProps")?;
            std::fs::remove_dir_all(subd.clone()+"\\word")?;
            std::fs::remove_file(subd.clone()+"\\[Content_Types].xml")?;

        }
    }

    Ok(())
}

// zip_file是文件的路径，target是目标文件夹的路径
pub fn extra(zip_file: &Path, target: &Path) {
    // 从路径得到打开文件
    let achieve = std::fs::File::open(zip_file).expect("未找到文件");

    let mut zip = zip::ZipArchive::new(achieve).expect("创建压缩包文件失败");
    // 目标路径不存在，则创建一个新的路径
    if !target.exists() {
        // 递归地创建文件夹
        fs::create_dir_all(target).unwrap_or_else(|_| {
            panic!("新建文件夹过程中出错");
        })
    }
    for i in 0..zip.len() {
        let mut file = zip.by_index(i).unwrap();
        let outpath = match file.enclosed_name() {
            Some(path) => Path::join(target, path),
            None => continue,
        };
        {
            let comment = file.comment();

            if !comment.is_empty() {
                println!("File {} comment:{}", i, comment);
            }
        }

        if file.name().ends_with('/') {
            println!("File {} extracted to \"{}\"", i, outpath.display());

            fs::create_dir_all(&outpath).unwrap();
        } else {
            println!(
                "File {} extracted to \"{}\"  ({})bytes",
                i,
                outpath.display(),
                file.size()
            );
            if let Some(p) = outpath.parent() {
                if !p.exists() {
                    fs::create_dir_all(&p).unwrap();
                }
            }
            // 创建文件
            let mut out_file = fs::File::create(&outpath).unwrap();
            // 拷贝文件
            io::copy(&mut file, &mut out_file).unwrap();
        }
    }
}

fn compress_dir(
    src_dir: &Path,
    target: &Path,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let zipfile = std::fs::File::create(target)?;
    let dir = WalkDir::new(src_dir);
    zip_dir(
        &mut dir.into_iter().filter_map(|e| e.ok()),
        src_dir.to_str().unwrap(),
        zipfile,
    )?;
    Ok(())
}

fn zip_dir<T>(
    it: &mut dyn Iterator<Item = DirEntry>,
    prefix: &str,
    writer: T,
) -> zip::result::ZipResult<()>
where
    T: Write + Seek,
{
    let mut zip = zip::ZipWriter::new(writer);
    let options = FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(9))
        .unix_permissions(0o755);
    let mut buffer = Vec::new();
    for entry in it {
        let path = entry.path();
        if !path.ends_with(".docx") {
            let name = path.strip_prefix(Path::new(prefix)).unwrap();
            if path.is_file()
                && !path
                    .file_name()
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .ends_with(".docx")
            {
                println!("adding file {:?} as {:?} ...", path, name);
                zip.start_file(name.to_string_lossy(), options)?;
                let mut f = File::open(path)?;
                f.read_to_end(&mut buffer)?;
                zip.write_all(&buffer)?;
                buffer.clear();
            } else if !name.as_os_str().is_empty() && !name.to_str().unwrap().ends_with("docx") {
                zip.add_directory(name.to_string_lossy(), options)?;
            }
        }
    }
    zip.finish()?;
    Result::Ok(())
}
