//! 图片上传前的格式识别与转换（对照 Oolong `PictureFormat.kt` 与 `UploadPicture.kt`）。
//!
//! 规则：
//! 1. 通过文件头魔数识别真实格式（JPG / PNG / GIF / WebP），不依赖扩展名或前端 MIME；
//! 2. 体积（普通 5 MiB / 原图 10 MiB）与像素数（普通 16M / 原图 32M）均在限制内且方向正向时：
//!    - **GIF** 原样直通，完整保留动图帧；
//!    - **PNG** 原样直通，保留透明通道与高锐度文字截图；
//!    - **JPEG** 仅剥离 APP1 / APP13 / COM 等隐私元数据段后原样直通，不做像素重编码。
//! 3. WebP、带有 EXIF 旋转方向的 JPEG、或超限图片：解码并按 EXIF 旋正，透明通道铺白底，
//!    等比缩放到像素限制内并按分级质量（92 / 85 / 75）编码为标准 sRGB JPEG。

use std::io::Cursor;

use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, GenericImageView, ImageDecoder, ImageFormat, ImageReader, RgbImage};

use crate::error::TiebaError;

/// 非原图体积上限（5 MiB，与 Oolong `ImageUploader.IMAGE_MAX_SIZE` 一致）。
pub const NORMAL_MAX_BYTES: usize = 5 * 1024 * 1024;
/// 原图体积上限（10 MiB，与 Oolong `ImageUploader.ORIGIN_IMAGE_MAX_SIZE` 一致）。
pub const ORIGIN_MAX_BYTES: usize = 10 * 1024 * 1024;
/// 非原图重绘像素上限（1600 万像素）。
pub const NORMAL_MAX_PIXELS: u64 = 16_000_000;
/// 原图重绘像素上限（3200 万像素）。
pub const ORIGIN_MAX_PIXELS: u64 = 32_000_000;
/// 解码前允许的单个输入文件最大体积（防止超大文件占用过多内存）。
const MAX_INPUT_BYTES: usize = 40 * 1024 * 1024;
/// JPEG 单边最大像素数。
const JPEG_MAX_SIDE: u32 = 65_500;
/// JPEG 重编码尝试质量（由高到低）。
const JPEG_QUALITIES: [u8; 3] = [92, 85, 75];

/// 由魔数识别出的图片格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureFormat {
    Jpeg,
    Png,
    Gif,
    WebP,
}

impl PictureFormat {
    /// 根据文件头魔数识别图片格式；HEIC / AVIF 与未知格式分别给出提示。
    pub fn detect(bytes: &[u8]) -> Result<Self, TiebaError> {
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Ok(Self::Jpeg);
        }
        if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
            return Ok(Self::Png);
        }
        if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            return Ok(Self::Gif);
        }
        if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            return Ok(Self::WebP);
        }
        if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
            return Err(TiebaError::InvalidInput(
                "暂不支持 HEIC / AVIF 图片，请先转为 JPG 或 PNG".to_owned(),
            ));
        }
        Err(TiebaError::InvalidInput(
            "不支持的图片格式（仅支持 JPG / PNG / GIF / WebP）".to_owned(),
        ))
    }

    fn into_image_format(self) -> ImageFormat {
        match self {
            Self::Jpeg => ImageFormat::Jpeg,
            Self::Png => ImageFormat::Png,
            Self::Gif => ImageFormat::Gif,
            Self::WebP => ImageFormat::WebP,
        }
    }
}

/// 预处理结果：实际待上传字节、最终宽高及是否经过重编码转换。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedImage {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub was_converted: bool,
}

/// 根据格式、体积与 EXIF 方向预处理待上传图片（纯函数）。
pub fn prepare_for_upload(raw: &[u8], save_origin: bool) -> Result<PreparedImage, TiebaError> {
    if raw.is_empty() {
        return Err(TiebaError::InvalidInput("图片内容不能为空".to_owned()));
    }
    if raw.len() > MAX_INPUT_BYTES {
        return Err(TiebaError::InvalidInput(
            "单个图片文件不能超过 40 MB".to_owned(),
        ));
    }

    let fmt = PictureFormat::detect(raw)?;
    let max_bytes = if save_origin {
        ORIGIN_MAX_BYTES
    } else {
        NORMAL_MAX_BYTES
    };
    let max_pixels = if save_origin {
        ORIGIN_MAX_PIXELS
    } else {
        NORMAL_MAX_PIXELS
    };

    let mut decoder = ImageReader::with_format(Cursor::new(raw), fmt.into_image_format())
        .into_decoder()
        .map_err(|_| TiebaError::InvalidInput("无法读取这张图片，文件可能已损坏".to_owned()))?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 {
        return Err(TiebaError::InvalidInput("图片尺寸无效".to_owned()));
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let pixels = u64::from(width).saturating_mul(u64::from(height));

    // GIF 动图：在限制内一律原样直通以保留多帧动画；超限则明确报错（不悄悄静帧化）
    if fmt == PictureFormat::Gif {
        if raw.len() <= max_bytes && pixels <= max_pixels {
            return Ok(PreparedImage {
                bytes: raw.to_vec(),
                width,
                height,
                was_converted: false,
            });
        }
        return Err(TiebaError::InvalidInput(format!(
            "GIF 图片超过当前限制（最大 {} MB），请缩小后重试或开启原图上传",
            max_bytes / (1024 * 1024)
        )));
    }

    let upright = orientation == Orientation::NoTransforms;
    let within_limits = raw.len() <= max_bytes && pixels <= max_pixels;

    if upright && within_limits {
        match fmt {
            PictureFormat::Png => {
                return Ok(PreparedImage {
                    bytes: raw.to_vec(),
                    width,
                    height,
                    was_converted: false,
                });
            }
            PictureFormat::Jpeg => {
                let stripped = strip_jpeg_private_segments(raw);
                if stripped.len() <= max_bytes {
                    return Ok(PreparedImage {
                        bytes: stripped,
                        width,
                        height,
                        was_converted: false,
                    });
                }
            }
            PictureFormat::Gif | PictureFormat::WebP => {}
        }
    }

    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|_| TiebaError::InvalidInput("图片解码失败，文件可能已损坏".to_owned()))?;
    if orientation != Orientation::NoTransforms {
        img.apply_orientation(orientation);
    }

    reencode_to_jpeg(img, max_bytes, max_pixels)
}

/// 剥离 JPEG 中的 APP1（Exif/XMP）、APP13（IPTC）及 COM（注释）段，保留图像编码流与 ICC/JFIF 段。
/// 解析遇到异常结构时安全回退原文。
pub fn strip_jpeg_private_segments(raw: &[u8]) -> Vec<u8> {
    if raw.len() < 4 || raw[0] != 0xFF || raw[1] != 0xD8 {
        return raw.to_vec();
    }
    let mut out = Vec::with_capacity(raw.len());
    out.extend_from_slice(&raw[0..2]);
    let mut pos = 2usize;

    while pos < raw.len() {
        // 跳过冗余 0xFF 填充
        while pos < raw.len() && raw[pos] == 0xFF && raw.get(pos + 1) == Some(&0xFF) {
            pos += 1;
        }
        if pos + 1 >= raw.len() || raw[pos] != 0xFF {
            return raw.to_vec();
        }
        let marker = raw[pos + 1];
        // SOS（0xDA）或 EOI（0xD9）之后直接复制剩余编码流
        if marker == 0xDA || marker == 0xD9 {
            out.extend_from_slice(&raw[pos..]);
            return out;
        }
        // 无长度字段的独立标记（RST0..7、TEM）
        if marker == 0x00 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            out.extend_from_slice(&raw[pos..pos + 2]);
            pos += 2;
            continue;
        }
        if pos + 4 > raw.len() {
            return raw.to_vec();
        }
        let seg_len = u16::from_be_bytes([raw[pos + 2], raw[pos + 3]]) as usize;
        if seg_len < 2 || pos + 2 + seg_len > raw.len() {
            return raw.to_vec();
        }
        let seg_end = pos + 2 + seg_len;
        let is_private = matches!(marker, 0xE1 | 0xED | 0xFE);
        if !is_private {
            out.extend_from_slice(&raw[pos..seg_end]);
        }
        pos = seg_end;
    }
    out
}

/// 将图像（透明区域叠纯白底）缩放到限制内并按分级质量编码为 JPEG。
fn reencode_to_jpeg(
    img: DynamicImage,
    max_bytes: usize,
    max_pixels: u64,
) -> Result<PreparedImage, TiebaError> {
    let (orig_w, orig_h) = img.dimensions();
    let orig_pixels = u64::from(orig_w) * u64::from(orig_h);
    let max_dim = orig_w.max(orig_h);

    let mut scale = 1.0_f64;
    if orig_pixels > max_pixels {
        scale = scale.min((max_pixels as f64 / orig_pixels as f64).sqrt());
    }
    if max_dim > JPEG_MAX_SIDE {
        scale = scale.min(f64::from(JPEG_MAX_SIDE) / f64::from(max_dim));
    }

    for _ in 0..4 {
        let target_w = ((f64::from(orig_w) * scale).round() as u32).max(1);
        let target_h = ((f64::from(orig_h) * scale).round() as u32).max(1);
        let resized = if target_w == orig_w && target_h == orig_h {
            CowImg::Borrowed(&img)
        } else {
            CowImg::Owned(img.resize_exact(
                target_w,
                target_h,
                image::imageops::FilterType::CatmullRom,
            ))
        };
        let rgb = flatten_white(resized.as_ref());

        let mut last_len = usize::MAX;
        for &quality in &JPEG_QUALITIES {
            let mut buf = Vec::new();
            let mut encoder = JpegEncoder::new_with_quality(&mut buf, quality);
            encoder
                .encode(
                    rgb.as_raw(),
                    target_w,
                    target_h,
                    image::ExtendedColorType::Rgb8,
                )
                .map_err(|_| TiebaError::InvalidInput("图片压缩编码失败".to_owned()))?;
            last_len = buf.len();
            if buf.len() <= max_bytes {
                return Ok(PreparedImage {
                    bytes: buf,
                    width: target_w,
                    height: target_h,
                    was_converted: true,
                });
            }
        }
        scale *= (max_bytes as f64 / last_len.max(1) as f64).sqrt() * 0.9;
        if scale <= 0.05 {
            break;
        }
    }

    Err(TiebaError::InvalidInput(
        "图片太大，压缩后仍超过上传限制".to_owned(),
    ))
}

enum CowImg<'a> {
    Borrowed(&'a DynamicImage),
    Owned(DynamicImage),
}

impl CowImg<'_> {
    fn as_ref(&self) -> &DynamicImage {
        match self {
            Self::Borrowed(img) => img,
            Self::Owned(img) => img,
        }
    }
}

/// 将任意色彩空间的图像平铺到纯白背景的 RGB8，避免透明 PNG/WebP 转 JPEG 后出现黑底。
fn flatten_white(img: &DynamicImage) -> RgbImage {
    if !img.color().has_alpha() {
        return img.to_rgb8();
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (dst, src) in rgb.pixels_mut().zip(rgba.pixels()) {
        let [r, g, b, a] = src.0;
        if a == 255 {
            dst.0 = [r, g, b];
        } else if a == 0 {
            dst.0 = [255, 255, 255];
        } else {
            let alpha = u16::from(a);
            let inv = 255 - alpha;
            dst.0 = [
                ((u16::from(r) * alpha + 255 * inv) / 255) as u8,
                ((u16::from(g) * alpha + 255 * inv) / 255) as u8,
                ((u16::from(b) * alpha + 255 * inv) / 255) as u8,
            ];
        }
    }
    rgb
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, Rgba, RgbaImage};

    fn make_png(w: u32, h: u32, pixel: [u8; 4]) -> Vec<u8> {
        let img = RgbaImage::from_pixel(w, h, Rgba(pixel));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .expect("编码 PNG");
        out
    }

    fn make_webp(w: u32, h: u32, pixel: [u8; 4]) -> Vec<u8> {
        let img = RgbaImage::from_pixel(w, h, Rgba(pixel));
        let mut out = Vec::new();
        DynamicImage::ImageRgba8(img)
            .write_to(&mut Cursor::new(&mut out), ImageFormat::WebP)
            .expect("编码 WebP");
        out
    }

    fn make_animated_gif() -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut encoder = GifEncoder::new(&mut out);
            let f1 = Frame::from_parts(
                RgbaImage::from_pixel(4, 4, Rgba([255, 0, 0, 255])),
                0,
                0,
                Delay::from_numer_denom_ms(100, 1),
            );
            let f2 = Frame::from_parts(
                RgbaImage::from_pixel(4, 4, Rgba([0, 255, 0, 255])),
                0,
                0,
                Delay::from_numer_denom_ms(100, 1),
            );
            encoder.encode_frames([f1, f2]).expect("编码 GIF");
        }
        out
    }

    #[test]
    fn gif与png无损直通保留原字节() {
        let gif = make_animated_gif();
        let prep_gif = prepare_for_upload(&gif, false).expect("GIF 直通");
        assert!(!prep_gif.was_converted);
        assert_eq!(prep_gif.bytes, gif);
        assert_eq!((prep_gif.width, prep_gif.height), (4, 4));

        let png = make_png(12, 8, [0, 128, 255, 0]);
        let prep_png = prepare_for_upload(&png, false).expect("PNG 直通");
        assert!(!prep_png.was_converted);
        assert_eq!(prep_png.bytes, png);
        assert_eq!((prep_png.width, prep_png.height), (12, 8));
    }

    #[test]
    fn webp透明图转换jpeg铺白底() {
        let webp = make_webp(10, 10, [10, 20, 30, 0]);
        let prep = prepare_for_upload(&webp, false).expect("WebP 转 JPEG");
        assert!(prep.was_converted);
        assert_eq!(
            PictureFormat::detect(&prep.bytes).unwrap(),
            PictureFormat::Jpeg
        );
        let decoded = image::load_from_memory(&prep.bytes)
            .expect("解码转换后 JPEG")
            .to_rgb8();
        let px = decoded.get_pixel(0, 0).0;
        assert!(
            px[0] > 245 && px[1] > 245 && px[2] > 245,
            "透明底应为白色，实际 {px:?}"
        );
    }

    #[test]
    fn jpeg直通并剥离app1元数据() {
        let img = RgbImage::from_pixel(8, 8, image::Rgb([100, 150, 200]));
        let mut jpeg = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
            .expect("编码 JPEG");
        // 在 SOI 后插入一段伪造 APP1 (Exif)
        let mut with_exif = Vec::new();
        with_exif.extend_from_slice(&jpeg[..2]);
        with_exif.extend_from_slice(&[0xFF, 0xE1, 0x00, 0x0A]);
        with_exif.extend_from_slice(b"ExifSecret"); // 8 字节载荷 => seg_len 10? 2+8=10!
        with_exif.extend_from_slice(&jpeg[2..]);
        // 修正确切长度 2 + 10 = 12 -> 0x00, 0x0C
        with_exif[5] = 0x0C;

        let prep = prepare_for_upload(&with_exif, false).expect("JPEG 直通");
        assert!(!prep.was_converted);
        assert!(!prep.bytes.windows(10).any(|w| w == b"ExifSecret"));
        assert!(image::load_from_memory(&prep.bytes).is_ok());
    }

    #[test]
    fn 不支持格式返回可读错误() {
        let heic = b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00";
        assert!(matches!(
            PictureFormat::detect(heic),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            prepare_for_upload(&[], false),
            Err(TiebaError::InvalidInput(_))
        ));
        assert!(matches!(
            prepare_for_upload(b"plain text", false),
            Err(TiebaError::InvalidInput(_))
        ));
    }
}
