use std::env;
use std::fs;
use std::process;
use file_format::{FileFormat, Kind};
use std::path::Path;
use ffmpeg_sidecar::download::auto_download;
use ffmpeg_sidecar::command::FfmpegCommand;

struct Arguments {
    source: String,
}

impl Arguments {

    fn new(args: &[String]) -> Result<Arguments, &'static str> {
        if args.len() < 2 {
            return Err("too few arguments passed. use `vidc -h` for help.");
        } else if args.len() == 2 {
            let flag = args[1].clone();
            if flag == "-h" || flag == "--help" {
                println!("Description:\n\tvidc allows compression of videos.\nUsage:\n
                \t-h (--help): to open this page.\n\t-s (--source): specify the source video
                \n\t-f (--format): to specify the destination video format.");
                return Err("help");
            } else if flag == "-s" || flag == "--source" {
                 return Err("please specify path to source video");
            }  else {
                 return Err("unknown flag passed. use `vidc -h` for help.")
            }
        } else if args.len() == 3 {
            let flag = args[1].clone();
            if flag == "-s" || flag == "--source" {
                let video_path_str = args[2].clone();
                let video_source = match fs::exists(&video_path_str) {
                    Ok(true) => video_path_str,
                    Ok(false) => return Err("Video does not exist!"),
                    Err(_) => return Err("video could not be accessed!")
                };
                Ok(Arguments {
                    source: video_source
                })
            } else {
                return Err("unknown flag passed. use `vidc -h` for help.")
            }
        } else if args.len() > 3 {
            return Err("too many arguments. use `vidc -h` for help.");
        } else {
            return Err("unknown error. use `vidc -h` for help.")
        }
    }

}


fn is_valid_video_file<P: AsRef<Path>>(path: P) -> bool {
    let path = path.as_ref();
    if !path.is_file() {
        println!("not a file");
        return false;
    }

    match FileFormat::from_file(path) {
        Ok(format) => {
            // println!("{:?} --- {:?} == {:?} video succeded {}", format.name(), format.kind(), Kind::Video, format.kind() == Kind::Video);
            format.kind() == Kind::Video
        }
        Err(e) => {
            println!("error occured {}", e);
            false
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let passed_arguments: Vec<String> = env::args().collect();
    let program = passed_arguments[0].clone();
    let args: Arguments = Arguments::new(&passed_arguments).unwrap_or_else(
        |err| {
            if err.contains("help") {
                process::exit(0);
            } else {
                eprintln!("{}: {}", program, err);
                process::exit(0);
            }
        }
    );

    if !is_valid_video_file(&args.source) {
        eprintln!("{}: file path contains invalid video.", program);
        process::exit(0);
    } else {
        println!("Checking/Downloading FFmpeg...");
        auto_download()?;
        println!("Starting compression...");
        let mut child = FfmpegCommand::new()
            .input(args.source)
            .codec_video("libx264") // Use standard compressed H.264
            .args(["-crf", "28"])   // Increase compression ratio (smaller file size)
            .codec_audio("aac")     // Compress audio stream
            .output("compressed_output_file.mp4")
            .spawn()?;
        for event in child.iter()? {
            match event {
                ffmpeg_sidecar::event::FfmpegEvent::Log(level, msg) => {
                    println!("[{:?}] {}", level, msg);
                }
                ffmpeg_sidecar::event::FfmpegEvent::Done => {
                    println!("Video compressed successfully!");
                }
                _ => {}
            }
        }
        Ok(())
    }
    
}
