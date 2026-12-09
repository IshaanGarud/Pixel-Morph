# 🦀 Pixel Morph

**A Rust experiment in luminance-based image morphing.**

Pixel Morph transforms one image into another by sorting their pixels independently by brightness and mapping them according to their brightness rank.

Instead of directly blending two images, this project rearranges the colours of the input image to match the spatial structure of the target image.

## ✨ The Idea

Every pixel has a brightness value (luminance).

The algorithm:
1. Loads and resizes both images to identical dimensions.
2. Calculates the luminance of every pixel.
3. Sorts both images independently, from darkest to brightest.
4. Matches pixels with the same position in their respective sorted arrays.
5. Places the input pixel's colour at the corresponding target pixel's coordinates.

In short:

- **Input image:** Supplies the colours.
- **Target image:** Supplies the pixel positions.

The darkest pixel in the input is mapped to the darkest pixel position in the target, the second darkest to the second darkest, and so on.

## 🖼️ Example

### Input Image
![Input - Starry Night](images/starry_night.png)

### Target Image
![Target - Mona Lisa](images/mona_lisa.png)

### Result
![Pixel Morph Result](src/test_output.png)

The resulting image retains the colours of the input while adopting the brightness distribution and spatial arrangement of the target.

## ⚙️ How It Works

### 1. Luminance Calculation

Each RGB pixel is converted into a luminance value using:

\[
Y = 0.299R + 0.587G + 0.114B
\]

### 2. Independent Sorting

Both images are sorted independently in ascending order of luminance.

### 3. Pixel Mapping

For every index `n`:

- `sorted_input[n]` provides the colour.
- `sorted_target[n]` provides the coordinates.

### 4. Reconstruction

A new image buffer is created, and the mapped pixels are placed at their corresponding target coordinates.

## 🚀 Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- Cargo (included with Rust)

### Installation

Clone the repository:

```bash
git clone https://github.com/YOUR_USERNAME/pixel-morph.git
cd pixel-morph
```

Run the project:

```bash
cargo run --release
```

The generated image will be saved to:

```text
src/test_output.png
```

## 🛠️ Configuration

You can change the following constants in `src/main.rs`:

```rust
const SIZE: (u32, u32) = (500, 500);

const INPUT_IMAGE_PATH: &str = "images/starry_night.png";
const TARGET_IMAGE_PATH: &str = "images/mona_lisa.png";
const OUTPUT_IMAGE_PATH: &str = "src/test_output.png";
```

Change the input and target image paths to experiment with different combinations.

## 📁 Project Structure

```text
pixel-morph/
│
├── images/
│   ├── mona_lisa.png
│   ├── starry_night.png
│   ├── scream.png
│   └── lilies.png
│
├── src/
│   ├── main.rs
│   └── test_output.png
│
├── Cargo.toml
├── Cargo.lock
├── Note.md
├── OUTPUT.png
└── README.md
```

## 🔬 Experiments

Try combining different images and observe how their brightness distributions influence the resulting morph.

Some interesting combinations to explore:
- Paintings with significantly different brightness distributions.
- Portraits with landscapes.
- Images with high contrast versus images with relatively uniform lighting.

## 📌 Notes

This project was created as a personal Rust programming experiment to explore image processing, pixel manipulation, sorting, and coordinate mapping.

No AI was used in the implementation.

---

**Built with Rust 🦀**

