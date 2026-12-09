/* 
    *LOGIC
    1. sorted_input and sorted_target are two arays of the pixels of the images sorted by their luminance (independently).
    ? Sorted_input and Sorted_target hold Luma<u8> instead of Rgb<u8>, we only need position of target and only color of input.
    2. map then such that the (sorted_input[n] = nth darkest pixel of input) && (sorted_target[n] = nth darkest pixel of output).
    3. Make a new buffer
    4. final.pixel_at(x, y) = Pixel(
        x = sorted_target[n].x,
        y = sorted_target[n].y,
        color = sorted_input[n].color
    )
    Note that the x, y and n are interdependent here (n derives x, y or viceversa)

    By this, the darkest pixel in input is replaced by the darkest pixel of target
    input image gives the position      target image gives the color.
    
    ! No ai was used for this entire projcet. I wrote this big ass comment to refer to the formulas when needed.
*/

#[allow(nonstandard_style)]
#[allow(unused)]

use image::{ImageReader, DynamicImage, GenericImageView};
use image::{ GenericImage, Pixel, Rgb, imageops::FilterType::Lanczos3};

// The SIZE parameter can be made dynamic eg: the output image will be the same size as that of the target image
const SIZE: (u32, u32) = (500, 500);

const INPUT_IMAGE_PATH: &str = "images/starry_night.png"; // The image which you want to morph
const TARGET_IMAGE_PATH: &str = "images/mona_lisa.png"; // The image to morph into 
const OUTPUT_IMAGE_PATH: &str = "src/test_output.png"; // The path of the output image

fn get_brightness(pixel: &Rgb<u8>) -> u8{
    (0.299 * pixel.0[0] as f32
        + 0.587 * pixel.0[1] as f32
        + 0.114 * pixel.0[2] as f32)
        .round() as u8
}

fn main() {
    let target_img_buffer = match ImageReader::open(TARGET_IMAGE_PATH) {
        Ok(img_bufreader) => img_bufreader.decode().unwrap(),
        Err(e) => panic!("{}",
            format!("Error :- {} \t target image not found!", e)
        )
    }.resize_exact(SIZE.0, SIZE.1, Lanczos3);

    let input_img_buffer = match ImageReader::open(INPUT_IMAGE_PATH) {
        Ok(img_bufreader) => img_bufreader.decode().unwrap(),
        Err(e) => panic!("{}",
            format!("Error :- {} \t input image not found!", e)
        )
    }.resize_exact(SIZE.0, SIZE.1, Lanczos3);
    


    // ? Sort the target_img by luminance
    let target_img_lum = target_img_buffer.to_rgb8();
    let sorted_target_vec= {
        let mut sorted_iter: Vec<(u32, u32, &Rgb<u8>)> = vec![];

        for p in target_img_lum.enumerate_pixels() {
            sorted_iter.push(p);
        }

        let _ = sorted_iter.sort_by_key(
            |l| 
            get_brightness(l.2)
        );
        sorted_iter
    };


    // ? Sort the input_img by luminance
    let input_img_lum = input_img_buffer.to_rgb8();
    let sorted_input_vec = {

        let mut sorted_inp_iter: Vec<(u32, u32, &Rgb<u8>)> = vec![];

        for p in input_img_lum.enumerate_pixels() {
            sorted_inp_iter.push(p);
        }

        let _ = sorted_inp_iter.sort_by_key(
            |l| 
            get_brightness(l.2)
        );
        sorted_inp_iter

    };

    let mut output_img_buffer = DynamicImage::new_rgb8(SIZE.0, SIZE.1);

    const LEN: usize = (SIZE.0 * SIZE.1) as usize;
    for k in 0..LEN{
        let new_pixel_pos = sorted_target_vec[k];
        let new_pixel_colour = sorted_input_vec[k].2;

        output_img_buffer.put_pixel(new_pixel_pos.0, new_pixel_pos.1, new_pixel_colour.to_rgba());
    }

    // input image gets converted to the target image

    let _ = output_img_buffer.save(OUTPUT_IMAGE_PATH);

}