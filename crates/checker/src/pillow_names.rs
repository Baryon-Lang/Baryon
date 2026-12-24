//! What to write instead of a name of Pillow's that `images` does another way (roadmap 4.8.40).
//!
//! `images` has Pillow's names (decision 0102), so a Pillow program mostly needs a changed import.
//! Where Baryon has another form, the compiler's error says which. A name is listed only while
//! `images` lacks it, so adding it deletes its line.

/// The note for a class of the standard module `images` named `class` that has no field or method
/// `wanted`, when Pillow's class has one.
pub(crate) fn member_note(class: &str, wanted: &str) -> Option<&'static str> {
    if class != "Image" {
        return None;
    }
    let note = match wanted {
        "Transpose" | "FLIP_LEFT_RIGHT" | "FLIP_TOP_BOTTOM" | "ROTATE_90" | "ROTATE_180"
        | "ROTATE_270" | "TRANSPOSE" | "TRANSVERSE" => {
            "import it beside `Image`: `from images import Image, Transpose`, then \
             `Transpose.FLIP_LEFT_RIGHT`"
        }
        "Resampling" | "NEAREST" | "BOX" | "BILINEAR" | "HAMMING" | "BICUBIC" | "LANCZOS"
        | "ANTIALIAS" => {
            "import it beside `Image`: `from images import Image, Resampling`, then \
             `Resampling.LANCZOS`"
        }
        "show" => "save it and open the file in a viewer: `image.save(\"look.png\")`",
        "seek" | "tell" | "is_animated" => {
            "`Image.open(path, page=1)` opens the second picture of an animation or a TIFF file, \
             and `Image.open_all(path)` gives a list of them all"
        }
        "n_frames" => "`len(Image.open_all(path))` counts the pictures of a file",
        "load" | "close" | "verify" => {
            "`Image.open` reads the whole file and closes it, and raises `OSError` for a damaged \
             one, so there is nothing left to do"
        }
        "getdata" | "get_flattened_data" | "putdata" | "tobytes" | "frombytes" | "frombuffer" => {
            "`image.to_array(u8)` gives the pixels as an array, and `Image.fromarray(pixels)` \
             makes a picture of one"
        }
        "getextrema" => {
            "the array has them: `pixels = image.to_array(u8)`, then `pixels.min()` and \
             `pixels.max()`"
        }
        "getbands" => "`image.mode` names the channels, and `image.split()` gives them",
        "getpalette" | "putpalette" => {
            "`image.palette()` gives the colours, and `Image.from_indexes(indexes, palette)` makes \
             a picture with other ones"
        }
        "transform" => "`images.transforms` has it: `from images.transforms import Transform`",
        "alpha_composite" => {
            "`with_layer(image, other)` lays one picture on another by its alpha: \
             `from images.layers import with_layer`"
        }
        "composite" => "paste through a mask: `image2.paste(image1, (0, 0), mask)`",
        "reduce" => {
            "shrink by a whole number with the filter `BOX`: \
             `image.resize((image.width // 2, image.height // 2), Resampling.BOX)`"
        }
        "MAX_IMAGE_PIXELS" => "the limit is an argument: `Image.open(path, max_pixels=...)`",
        "info" | "getexif" => {
            "the notes in a file are not kept yet; `Image.open` turns a photo upright by its \
             orientation note"
        }
        "effect_noise" | "effect_mandelbrot" => "`images.render` has `noise` and `mandelbrot`",
        "effect_spread" => "`images.filters` has `spread`",
        _ => return None,
    };
    Some(note)
}

/// The note for a method `method` of `Image` that has no parameter `wanted`, when Pillow's has one.
pub(crate) fn parameter_note(method: &str, wanted: &str) -> Option<&'static str> {
    let note = match (method, wanted) {
        ("save", "optimize" | "progressive") => {
            "leave it out: the picture is the same without it. `quality` sets the size of a JPEG \
             file, and `compress_level` that of a PNG or TIFF file"
        }
        ("save", "save_all" | "append_images" | "duration" | "loop") => {
            "`Image.save_all(path, frames, duration=100, loop=0)` writes a list of pictures as an \
             animation"
        }
        ("save", "dpi" | "exif" | "icc_profile" | "pnginfo") => {
            "notes beside the pixels are not written yet: leave it out"
        }
        ("open", "mode" | "formats") => {
            "leave it out: the first bytes of the file say what kind it is"
        }
        ("resize" | "thumbnail", "reducing_gap") => {
            "leave it out: every pixel is weighed, which gives the best picture"
        }
        ("convert", "dither" | "palette" | "colors") => {
            "`image.quantize(colors)` makes a picture with a palette"
        }
        _ => return None,
    };
    Some(note)
}

/// The note for `images.<module>`, read or called where `images` has nothing of that name, when it
/// is a module or a function of Pillow's.
pub(crate) fn module_note(module: &str) -> Option<&'static str> {
    let note = match module {
        "ImageDraw" => {
            "shapes are drawn on the picture itself: `image.line((0, 0, 99, 99), fill=\"red\")`, \
             and so with `rectangle` and `ellipse`; `images.paths` has polygons and curves"
        }
        "ImageFont" => "`images.fonts` has it: `from images.fonts import Font`",
        "ImageColor" => "a colour is written as text wherever one is wanted, such as `\"#ff8800\"`",
        "ImageSequence" => "`for frame in Image.open_all(path):` goes over the pictures of a file",
        "ImageStat" | "ImageMath" => {
            "an array does the arithmetic: `pixels = image.to_array(f32)`, then `pixels.mean()`"
        }
        "ImageMorph" => "`dilate` and `erode` are in `images.filters`",
        "ImageTransform" => "`images.transforms` has it: `from images.transforms import Transform`",
        "ImageShow" => "save the picture and open the file in a viewer: `image.save(\"look.png\")`",
        "open" | "new" | "fromarray" | "merge" | "blend" => {
            "it belongs to the class `Image`: `from images import Image`, then `Image.open(path)`"
        }
        _ => return None,
    };
    Some(note)
}
