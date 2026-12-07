//! 贴吧客户端 protobuf 消息（build.rs 由 proto/ 生成，来源见 proto/NOTICE.md）。

/// 贴吧协议全部消息，生成自 `src-tauri/proto/`。
#[allow(clippy::all)] // 生成代码，不做 lint 检查
pub mod tb {
    include!(concat!(env!("OUT_DIR"), "/_.rs"));

    use crate::error::TiebaError;

    impl Error {
        /// errorno 非 0 时转为 [`TiebaError::Api`]，为 0 时通过。
        pub fn ensure_ok(&self) -> Result<(), TiebaError> {
            if self.errorno != 0 {
                Err(TiebaError::Api {
                    code: i64::from(self.errorno),
                    message: self.errmsg.clone(),
                })
            } else {
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::tb::Error;
    use crate::error::TiebaError;

    #[test]
    fn errorno为0时通过() {
        assert!(Error::default().ensure_ok().is_ok());
    }

    #[test]
    fn errorno非0转成业务错误() {
        let err = Error {
            errorno: 4,
            errmsg: "吧不存在".to_owned(),
        };
        match err.ensure_ok() {
            Err(TiebaError::Api { code: 4, message }) => assert_eq!(message, "吧不存在"),
            other => panic!("应返回业务错误，实际 {other:?}"),
        }
    }
}
