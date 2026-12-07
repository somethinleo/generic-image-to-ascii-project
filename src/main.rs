    use image::DynamicImage;
    use image::GenericImageView;
    use image::AnimationDecoder;
    use image::codecs::gif::GifDecoder;
    use std::fs::File;
    use std::io::BufReader;
    use std::thread;
    use std::time::Duration;
    use std::io::{self, Write};
    use clap::Parser;
    use crossterm::{
        event::{self, Event, KeyCode},
        terminal::{disable_raw_mode, enable_raw_mode},
    };

    #[derive(Parser)]
    #[command(disable_help_flag = true)]
    struct Args{
        #[arg(long = "gif")]
        gifting: bool,
        #[arg(short = 's')]
        size: Option<u32>,
        #[arg()]
        input: String,
    }

    fn printImage(img: DynamicImage, size: u32, what:bool){
        let imgPixels = img.into_rgb8();
        let pallete = String::from("░▒▓█");
        // let pallete = String::from(".:=+*#%@");
        // let pallete = String::from(" .,-~:;=!*#$@&WM%B80Q96421?/+");
        let palette_chars: Vec<char> = pallete.chars().collect();
        let dimension = size;

        let palleteSize = pallete.chars().count();
        let (width, height) = imgPixels.dimensions();
        let stepx: f32 = width as f32 / dimension as f32; 
        let stepy: f32 = stepx * 2.0; 
        
        for y in 0..(height as f32/stepy) as u32{
            
            for x in 0..(width as f32/stepx) as u32{
                let px = imgPixels.get_pixel((x as f32*(stepx)) as u32,(y as f32 *stepy) as u32);
                let [r,g,b] = px.0;
                let luma = (r as f32 * 0.299) + (g as f32 * 0.587) + (b as f32 * 0.114);
                print!("\x1b[38;2;{r};{g};{b}m{}", palette_chars[(((luma/255.0)*(palleteSize-1) as f32) as usize)]);
            }
            print!("\r\n");
            if y+1 >= (height as f32/stepy) as u32{
                print!("\x1b[s");
            }
        }
        if what{
            print!("\x1b[0m");
            // print!("\x1b[{}F", ((height as f32/stepy) as u32));
            print!("\x1b[H");
        }
        
        
    }
    fn main() -> std::io::Result<()> {
        let args = Args::parse();
        let mode = args.gifting;
        let source = args.input;
        let idksize = args.size;
        let magnitude: u32;
        match idksize {
            Some(num) => magnitude = num,
            None => magnitude = 50,
        }  

        // this here is a debug comment because testing the damn thing with clap enabled is hell.
        // let mode = true;
        // let source = "/home/leo/Pictures/tetolick.gif";
        // let magnitude = 50;

        if !mode{
            let img = image::open(source)
            .expect("this image failed to open.");
            printImage(img, magnitude, false);
        }else{
            print!("\x1b[?1049h");
            let gif = File::open(source).expect("failed to open gif file.");
            let reader = BufReader::new(gif);
            let decoder = GifDecoder::new(reader).expect("gif file error");
            let mut loadedFrames: Vec<DynamicImage> = Vec::new(); 
            let mut delayms: Vec<u64> = Vec::new();
            print!("\x1b[?25l");
            io::stdout().flush().expect("stdout failed idk");
            for (i, frame) in decoder.into_frames().enumerate(){
                let frame = frame.expect("frame error");
                let (num, den) = frame.delay().numer_denom_ms();
                
                let mut ms = if den == 0{
                    10
                }else{
                    ((num as f64/den as f64).round() as u64 ).max(10)
                };
                
                delayms.push(ms);
                let img = DynamicImage::ImageRgba8(frame.into_buffer());
                loadedFrames.push(img); 
            }


            enable_raw_mode()?;
            let mut i = 0;
            loop {
            let delay = Duration::from_millis(delayms[i]);
                if event::poll(delay)? {
                    if let Event::Key(key) = event::read()? {
                        if key.code == KeyCode::Char('q') {
                            print!("\x1b[u");
                            break;
                        }
                    }
                }
                
                printImage(loadedFrames[i].clone(),magnitude, true);

                i = (i + 1) % loadedFrames.len();
            }
        }
        print!("\x1b[?1049l");
        print!("\x1b[?25h");
        print!("\x1b[0m");
        if mode{
            disable_raw_mode()?;

        }
        Ok(())
    }
