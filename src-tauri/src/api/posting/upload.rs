//! 图片上传：`/c/s/uploadPicture`，走 [`ApiClient::app_multipart`]（App 表单主机的
//! multipart 通道）。
//!
//! 请求形态取 Oolong `UploadRemoteDataSource.uploadPictureChunk` 与 `MultipartFormBody`：
//! 文本字段（业务字段 + 凭据）由通道补公共参数并用 App 盐签名（`sign` 追加在最后，
//! 与本项目 App 表单通道同一套签名），后跟一个名为 `chunk` 的文件部件。
//! 采用单块上传（`chunkNo=1`、`isFinish=1`，TiebaDesktop
//! `tieba_image_uploader.py::upload_single_img` 的做法）；`resourceId` 用图片
//! 内容的 MD5 大写十六进制（TiebaDesktop）。字段集取 Oolong（含水印三态
//! `pic_water_type` 与条件字段 `user_name` / `forum_name` / `small_flow_fname`），
//! 另带 TiebaDesktop 的 `support_image="jepgwebp"`（原文如此）。凭据经
//! [`Session::cred_form`] 随表单发送（上传不签 Cookie、不带 tbs，两家参考库一致）。
//!
//! 响应解析取两家并集：`error_code` 走 [`check_app_error`]（TiebaDesktop 的
//! `UploadedImage.status_code` 同源），成功取 `picId` 与 `picInfo.originPic`
//! （Oolong `UploadPictureResponse`），并按 Oolong 客户端的用法拼出可直接插入
//! 正文的内容片段 `#(pic,picId,w,h)`。
//!
//! 图片宽高由调用方传入（前端能直接量出；参考库在客户端解码图片得到）。

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::TiebaError;
use crate::http::{ApiClient, check_app_error};
use crate::session::Session;
use md5::{Digest, Md5};

/// 分块上传默认块大小（512_000 字节，对齐 Oolong `ImageUploader.DEFAULT_CHUNK_SIZE`）。
pub const DEFAULT_CHUNK_SIZE: usize = 512_000;

/// 接口路径（App 表单主机）。
const UPLOAD_PATH: &str = "/c/s/uploadPicture";

/// multipart 请求体里文件部件的字段名（Oolong / TiebaDesktop 一致）。
const FILE_FIELD: &str = "chunk";

/// 图片水印类型（对照 Oolong `PictureWatermark`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum PictureWatermark {
    /// 不加水印。
    #[default]
    None,
    /// 加用户名水印（`pic_water_type=1`，表单带 `user_name`）。
    UserName,
    /// 加吧名水印（`pic_water_type=2`，表单带 `forum_name`）。
    ForumName,
}

/// 一次图片上传的输入：原始字节 + 尺寸 + 水印选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImageUpload {
    /// 图片原始字节（PNG / JPG / GIF / WebP，参考库支持这些格式）。
    pub bytes: Vec<u8>,
    /// 图片宽度（像素，须为正数）。
    pub width: u32,
    /// 图片高度（像素，须为正数）。
    pub height: u32,
    /// 目标吧名（`small_flow_fname` 字段；可空）。
    pub forum_name: String,
    /// 水印类型。
    pub watermark: PictureWatermark,
    /// 是否保留原图（`saveOrigin`）。
    pub save_origin: bool,
}

/// 前端直接送原图 Base64，由 Rust 端识别魔数、EXIF 旋正并决定无损直通或转码 JPEG。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RawImageUpload {
    /// 原始图片文件字节的 Base64 编码。
    pub bytes_base64: String,
    /// 目标吧名（`small_flow_fname` 字段；可空）。
    pub forum_name: String,
    /// 水印类型。
    pub watermark: PictureWatermark,
    /// 是否按原图标准保留（≤ 10 MB 传原图，否则 ≤ 5 MB）。
    pub save_origin: bool,
}

/// 上传成功的图片：直接可用于发帖内容。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UploadedImage {
    /// 服务端分配的图片 id（`picId`）。
    pub pic_id: String,
    /// 原图宽度（响应 `picInfo.originPic.width`，取不到时回退入参）。
    pub width: i64,
    /// 原图高度。
    pub height: i64,
    /// 原图地址（`originPic.picUrl`，带时效，参考库建议不要持久化）。
    pub url: String,
    /// 可直接插入正文的内容片段 `#(pic,picId,w,h)`（Oolong 客户端的拼法）。
    pub content_tag: String,
}

/// 从 Base64 原文件字节预处理（直通 GIF/PNG/JPEG 或转换/缩放为 JPEG）并分块上传。
pub async fn upload_raw_image(
    client: &ApiClient,
    session: &Session,
    raw: RawImageUpload,
) -> Result<UploadedImage, TiebaError> {
    let decoded = BASE64_STANDARD
        .decode(raw.bytes_base64.trim())
        .map_err(|_| TiebaError::InvalidInput("图片 Base64 数据格式错误".to_owned()))?;
    let save_origin = raw.save_origin;
    let prepared = tauri::async_runtime::spawn_blocking(move || {
        super::image_prep::prepare_for_upload(&decoded, save_origin)
    })
    .await
    .map_err(|err| TiebaError::Storage(format!("图片预处理任务中断: {err}")))??;

    upload_image(
        client,
        session,
        ImageUpload {
            bytes: prepared.bytes,
            width: prepared.width,
            height: prepared.height,
            forum_name: raw.forum_name,
            watermark: raw.watermark,
            save_origin: raw.save_origin,
        },
    )
    .await
}

/// 上传图片（需登录态；游客由服务端返回未登录错误）。
/// 小于等于 `DEFAULT_CHUNK_SIZE` 走单块表单；大图自动按 512000 字节分块上传。
pub async fn upload_image(
    client: &ApiClient,
    session: &Session,
    image: ImageUpload,
) -> Result<UploadedImage, TiebaError> {
    if image.bytes.len() <= DEFAULT_CHUNK_SIZE {
        let form = build_upload_form(session, &image)?;
        let value = client
            .app_multipart(UPLOAD_PATH, &form, FILE_FIELD, &image.bytes)
            .await?;
        return parse_upload_response(&value, image.width, image.height);
    }

    let chunks = build_chunk_forms(session, &image, DEFAULT_CHUNK_SIZE)?;
    let mut last_value = Value::Null;
    for (form, slice) in chunks {
        last_value = client
            .app_multipart(UPLOAD_PATH, &form, FILE_FIELD, slice)
            .await?;
    }
    parse_upload_response(&last_value, image.width, image.height)
}

/// 构造单块上传文本字段（纯函数）：业务字段 + 凭据（经 [`Session::cred_form`]）。
/// 公共参数的补全与 App 盐签名由 [`ApiClient::app_multipart`] 统一完成。
/// 公开给 `probe_posting` 做 dry-run。
pub fn build_upload_form(
    session: &Session,
    image: &ImageUpload,
) -> Result<Vec<(String, String)>, TiebaError> {
    build_chunk_form_with_resource(session, image, &md5_upper_hex(&image.bytes), 1, true)
}

/// 单个上传分块的 `(表单字段列表, 分块字节切片)`。
pub type ChunkForm<'a> = (Vec<(String, String)>, &'a [u8]);

/// 构造多块上传序列（纯函数）：`resourceId = MD5_UPPER + chunk_size`（对照 Oolong）。
pub fn build_chunk_forms<'a>(
    session: &Session,
    image: &'a ImageUpload,
    chunk_size: usize,
) -> Result<Vec<ChunkForm<'a>>, TiebaError> {
    let chunk_size = chunk_size.max(1);
    let md5 = md5_upper_hex(&image.bytes);
    let resource_id = format!("{md5}{chunk_size}");
    let total = image.bytes.len().div_ceil(chunk_size);
    let mut out = Vec::with_capacity(total);
    for (idx, slice) in image.bytes.chunks(chunk_size).enumerate() {
        let chunk_no = idx + 1;
        let is_finish = chunk_no == total;
        let form =
            build_chunk_form_with_resource(session, image, &resource_id, chunk_no, is_finish)?;
        out.push((form, slice));
    }
    Ok(out)
}

fn md5_upper_hex(bytes: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect()
}

fn build_chunk_form_with_resource(
    session: &Session,
    image: &ImageUpload,
    resource_id: &str,
    chunk_no: usize,
    is_finish: bool,
) -> Result<Vec<(String, String)>, TiebaError> {
    if image.bytes.is_empty() {
        return Err(TiebaError::InvalidInput("图片内容不能为空".to_owned()));
    }
    if image.width == 0 || image.height == 0 {
        return Err(TiebaError::InvalidInput(format!(
            "图片宽高必须为正数: {}x{}",
            image.width, image.height
        )));
    }
    if image.watermark == PictureWatermark::ForumName && image.forum_name.trim().is_empty() {
        return Err(TiebaError::InvalidInput(
            "加吧名水印时 forum_name 不能为空".to_owned(),
        ));
    }

    let mut form = vec![
        ("alt".to_owned(), "json".to_owned()),
        ("resourceId".to_owned(), resource_id.to_owned()),
        ("chunkNo".to_owned(), chunk_no.to_string()),
        (
            "isFinish".to_owned(),
            if is_finish { "1" } else { "0" }.to_owned(),
        ),
        ("is_bjh".to_owned(), "0".to_owned()),
        ("size".to_owned(), image.bytes.len().to_string()),
        ("width".to_owned(), image.width.to_string()),
        ("height".to_owned(), image.height.to_string()),
        ("groupId".to_owned(), "1".to_owned()),
        (
            "saveOrigin".to_owned(),
            i32::from(image.save_origin).to_string(),
        ),
        (
            "pic_water_type".to_owned(),
            watermark_type(image.watermark).to_owned(),
        ),
    ];
    match image.watermark {
        // Oolong：user_name 只在用户名水印时带；forum_name 只在吧名水印且非空时带
        PictureWatermark::UserName => {
            if let Some(name) = session.user.as_ref().map(|user| user.name.as_str())
                && !name.is_empty()
            {
                form.push(("user_name".to_owned(), name.to_owned()));
            }
        }
        PictureWatermark::ForumName => {
            form.push(("forum_name".to_owned(), image.forum_name.clone()));
        }
        PictureWatermark::None => {}
    }
    if !image.forum_name.is_empty() {
        form.push(("small_flow_fname".to_owned(), image.forum_name.clone()));
    }
    // TiebaDesktop：声明支持的图片格式（原文如此）
    form.push(("support_image".to_owned(), "jepgwebp".to_owned()));
    // 凭据随表单（Oolong 的 form 参数同样带 BDUSS / stoken，并参与签名）
    form.extend(session.cred_form());
    Ok(form)
}

/// 水印类型取值（Oolong `PictureWatermark.type`）。
fn watermark_type(watermark: PictureWatermark) -> &'static str {
    match watermark {
        PictureWatermark::None => "0",
        PictureWatermark::UserName => "1",
        PictureWatermark::ForumName => "2",
    }
}

/// 解析上传响应（纯函数）：`error_code` 走 [`check_app_error`]，成功取 `picId` 与
/// `picInfo/originPic`（Oolong 的响应结构）；宽高取不到时回退入参值。
pub(crate) fn parse_upload_response(
    value: &Value,
    fallback_width: u32,
    fallback_height: u32,
) -> Result<UploadedImage, TiebaError> {
    check_app_error(value)?;
    let pic_id = value
        .get("picId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if pic_id.is_empty() {
        return Err(TiebaError::Decode("上传响应缺少 picId".to_owned()));
    }
    let origin = value
        .pointer("/picInfo/originPic")
        .ok_or_else(|| TiebaError::Decode("上传响应缺少 picInfo.originPic".to_owned()))?;
    let width = field_num(origin, "width").unwrap_or(i64::from(fallback_width));
    let height = field_num(origin, "height").unwrap_or(i64::from(fallback_height));
    let url = field_str(origin, "picUrl");
    Ok(UploadedImage {
        content_tag: format!("#(pic,{pic_id},{width},{height})"),
        pic_id: pic_id.to_owned(),
        width,
        height,
        url,
    })
}

/// 数字（或数字字符串）字段，缺失 / 无法识别为 `None`。
fn field_num(item: &Value, what: &str) -> Option<i64> {
    let raw = item.get(what)?;
    raw.as_i64()
        .or_else(|| raw.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
}

/// 字符串字段，缺失或非字符串为空串。
fn field_str(item: &Value, what: &str) -> String {
    item.get(what)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::test_support::fake_creds;
    use serde_json::json;

    fn image() -> ImageUpload {
        ImageUpload {
            bytes: b"fake-png-bytes".to_vec(),
            width: 100,
            height: 200,
            forum_name: "测试吧".to_owned(),
            watermark: PictureWatermark::None,
            save_origin: false,
        }
    }

    fn logged_session() -> Session {
        Session {
            creds: Some(fake_creds()),
            user: Some(crate::session::SelfInfo {
                uid: 42,
                name: "测试昵称".to_owned(),
                portrait: "p".to_owned(),
            }),
            tbs: Some("FAKE_TBS_FOR_TEST".to_owned()),
        }
    }

    fn find<'a>(form: &'a [(String, String)], key: &str) -> Option<&'a str> {
        form.iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    #[test]
    fn 上传表单字段() {
        let form = build_upload_form(&logged_session(), &image()).expect("form");
        // resourceId 是图片内容的 MD5 大写十六进制
        let mut hasher = Md5::new();
        hasher.update(b"fake-png-bytes");
        let expect_md5: String = hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02X}"))
            .collect();
        assert_eq!(find(&form, "resourceId"), Some(expect_md5.as_str()));
        // 单块上传 + 尺寸 + 保存原图关闭 + 无水印
        assert_eq!(find(&form, "chunkNo"), Some("1"));
        assert_eq!(find(&form, "isFinish"), Some("1"));
        assert_eq!(find(&form, "size"), Some("14"));
        assert_eq!(find(&form, "width"), Some("100"));
        assert_eq!(find(&form, "height"), Some("200"));
        assert_eq!(find(&form, "saveOrigin"), Some("0"));
        assert_eq!(find(&form, "pic_water_type"), Some("0"));
        assert_eq!(find(&form, "small_flow_fname"), Some("测试吧"));
        assert_eq!(find(&form, "support_image"), Some("jepgwebp"));
        // 凭据随表单（由通道参与签名）；公共参数与 sign 也由通道补，这里不带
        assert_eq!(find(&form, "BDUSS"), Some("FAKE_BDUSS_FOR_TEST"));
        assert_eq!(find(&form, "stoken"), Some("FAKE_STOKEN_FOR_TEST"));
        assert!(find(&form, "_client_type").is_none());
        assert!(find(&form, "sign").is_none());
        // 上传不带 tbs（两家参考库一致）
        assert!(find(&form, "tbs").is_none());
    }

    #[test]
    fn 水印字段按类型携带() {
        let mut case = image();
        case.watermark = PictureWatermark::UserName;
        let form = build_upload_form(&logged_session(), &case).expect("form");
        assert_eq!(find(&form, "pic_water_type"), Some("1"));
        assert_eq!(find(&form, "user_name"), Some("测试昵称"));
        assert!(find(&form, "forum_name").is_none());

        case.watermark = PictureWatermark::ForumName;
        let form = build_upload_form(&logged_session(), &case).expect("form");
        assert_eq!(find(&form, "pic_water_type"), Some("2"));
        assert_eq!(find(&form, "forum_name"), Some("测试吧"));
        assert!(find(&form, "user_name").is_none());
    }

    #[test]
    fn 上传入参校验() {
        let session = logged_session();
        let mut case = image();
        case.bytes = Vec::new();
        assert!(matches!(
            build_upload_form(&session, &case),
            Err(TiebaError::InvalidInput(_))
        ));
        let mut case = image();
        case.width = 0;
        assert!(matches!(
            build_upload_form(&session, &case),
            Err(TiebaError::InvalidInput(_))
        ));
        let mut case = image();
        case.watermark = PictureWatermark::ForumName;
        case.forum_name = " ".to_owned();
        assert!(matches!(
            build_upload_form(&session, &case),
            Err(TiebaError::InvalidInput(_))
        ));
    }

    #[test]
    fn 解析上传成功响应() {
        let value = json!({
            "error_code": "0",
            "error_msg": "",
            "picId": "abc123",
            "picInfo": {
                "originPic": {"width": 640, "height": "480", "picUrl": "https://img.example/a.jpg"}
            }
        });
        let image = parse_upload_response(&value, 100, 200).expect("应解析成功");
        assert_eq!(image.pic_id, "abc123");
        // 宽高既认数字也认数字字符串
        assert_eq!(image.width, 640);
        assert_eq!(image.height, 480);
        assert_eq!(image.url, "https://img.example/a.jpg");
        assert_eq!(image.content_tag, "#(pic,abc123,640,480)");
    }

    #[test]
    fn 宽高取不到时回退入参() {
        let value = json!({"error_code": 0, "picId": "p", "picInfo": {"originPic": {}}});
        let image = parse_upload_response(&value, 100, 200).expect("应解析成功");
        assert_eq!(image.width, 100);
        assert_eq!(image.height, 200);
        assert!(image.url.is_empty());
        assert_eq!(image.content_tag, "#(pic,p,100,200)");
    }

    #[test]
    fn 上传错误与认不出的形态() {
        // error_code 非零：业务错误（数字与数字字符串都认）
        let value = json!({"error_code": 20001, "error_msg": "图片格式不支持"});
        assert!(matches!(
            parse_upload_response(&value, 1, 1),
            Err(TiebaError::Api { code: 20001, .. })
        ));
        let value = json!({"error_code": "20001", "error_msg": "图片格式不支持"});
        assert!(matches!(
            parse_upload_response(&value, 1, 1),
            Err(TiebaError::Api { code: 20001, .. })
        ));
        // 成功但没有 picId
        assert!(matches!(
            parse_upload_response(&json!({"error_code": "0"}), 1, 1),
            Err(TiebaError::Decode(_))
        ));
        // 缺 picInfo.originPic
        assert!(matches!(
            parse_upload_response(&json!({"error_code": "0", "picId": "p"}), 1, 1),
            Err(TiebaError::Decode(_))
        ));
    }

    #[test]
    fn 多块上传切片与finish标志正确() {
        let mut case = image();
        case.bytes = vec![0xAA; 1005];
        let chunks = build_chunk_forms(&logged_session(), &case, 400).expect("chunks");
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks[0].1.len(), 400);
        assert_eq!(chunks[1].1.len(), 400);
        assert_eq!(chunks[2].1.len(), 205);
        assert_eq!(find(&chunks[0].0, "chunkNo"), Some("1"));
        assert_eq!(find(&chunks[0].0, "isFinish"), Some("0"));
        assert_eq!(find(&chunks[1].0, "chunkNo"), Some("2"));
        assert_eq!(find(&chunks[1].0, "isFinish"), Some("0"));
        assert_eq!(find(&chunks[2].0, "chunkNo"), Some("3"));
        assert_eq!(find(&chunks[2].0, "isFinish"), Some("1"));
        assert!(find(&chunks[0].0, "resourceId").unwrap().ends_with("400"));
        assert_eq!(
            find(&chunks[0].0, "resourceId"),
            find(&chunks[2].0, "resourceId")
        );
    }
}
