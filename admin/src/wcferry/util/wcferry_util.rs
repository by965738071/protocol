use crate::wcferry::wcf::{AttachMsg, AudioMsg, DbNames, DbQuery, DbTables, DecPath, ForwardMsg, MemberMgmt, MsgTypes, PatMsg, PathMsg, RichText, RpcContacts, TextMsg, Transfer, Verification};
use crate::wcferry::{RoomMember, SelfInfo};
use crate::WCFERRY;
use anyhow::anyhow;
use log::debug;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use utoipa::ToSchema;

#[derive(Debug, Serialize, Deserialize)]
pub struct Image {
    /// 消息里的 id
    id: u64,
    /// 消息里的 extra
    extra: String,
    /// 存放目录，不存在则失败；没权限，亦失败
    dir: String,
    /// 超时时间，单位秒
    timeout: u8,
}

#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
#[serde(untagged)]
pub enum FieldContent {
    Int(i64),
    Float(f64),
    Utf8String(String),
    Base64String(String),
    None,
}


pub struct WcferryService {}

impl WcferryService {
    /// 查询登录状态
    pub fn is_login() -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.is_login()
    }

    /// 查询登录 wxid
    pub fn get_self_wxid() -> anyhow::Result<String> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_self_wxid()
    }

    /// 获取登录账号信息
    pub fn get_user_info() -> anyhow::Result<SelfInfo> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_user_info()
    }

    /// 获取所有联系人
    pub fn get_contacts() -> anyhow::Result<RpcContacts> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_contacts()
    }

    /// 获取所有可查询数据库
    pub fn get_dbs() -> anyhow::Result<DbNames> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_dbs()
    }

    /// 查询数据库下的表信息
    pub fn get_tables(db: String) -> anyhow::Result<DbTables> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_tables(db)
    }


    ///获取消息类型
    pub fn get_msg_types() -> anyhow::Result<MsgTypes> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.get_msg_types()
    }

    ///发送文本消息
    pub fn send_text(text_msg: TextMsg) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.send_text(text_msg)
    }


    /// 发送图片
    pub fn send_image(path_msg: PathMsg) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.send_image(path_msg)
    }

    ///发送文件
    pub fn send_file(path_msg: PathMsg) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.send_file(path_msg)
    }

    ///发送卡片消息
    pub fn send_rich_text(msg: RichText) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.send_rich_text(msg)
    }

    /// 发送拍一拍消息
    pub fn send_pat_msg(msg: PatMsg) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.send_pat_msg(msg)
    }

    ///转发消息
    pub fn forward_msg(msg: ForwardMsg) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.forward_msg(msg)
    }

    /// 保存语音消息
    pub fn save_audio(msg: AudioMsg) -> anyhow::Result<String> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.save_audio(msg)
    }

    /// 保存图片
    pub fn save_image(msg: Image) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;

        let attach_msg = AttachMsg {
            id: msg.id,
            thumb: "".to_string(),
            extra: msg.extra.clone(),
        };

        let result = wechat.download_attach(attach_msg)?;
        if result {
            let t = wechat.decrypt_image(DecPath {
                src: msg.extra.clone(),
                dst: msg.dir.clone(),
            })?;
            debug!("解码的图片 = {:?}",t);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// 接收转账
    pub fn recv_transfer(msg: Transfer) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.recv_transfer(msg)
    }


    /// 执行 SQL 查询数据库
    pub fn query_sql(msg: DbQuery) -> anyhow::Result<Vec<HashMap<String, FieldContent>>> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        match wechat.query_sql(msg) {
            Ok(origin) => {
                let rows = origin
                    .rows
                    .into_iter()
                    .map(|r| {
                        let mut row_map = HashMap::new();
                        for f in r.fields {
                            let utf8 = String::from_utf8(f.content.clone()).unwrap_or_default();
                            let content: FieldContent = match f.r#type {
                                1 => utf8.parse::<i64>().map_or(FieldContent::None, FieldContent::Int),
                                2 => utf8.parse::<f64>().map_or(FieldContent::None, FieldContent::Float),
                                3 => FieldContent::Utf8String(utf8),
                                4 => FieldContent::Base64String(base64::encode(f.content)),
                                _ => FieldContent::None,
                            };
                            row_map.insert(f.column, content);
                        }
                        row_map
                    })
                    .collect::<Vec<_>>();
                Ok(rows)
            }
            Err(error) => {
                Err(anyhow!(error))
            }
        }
    }


    /// 通过好友申请
    pub fn accept_new_friend(msg: Verification) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.accept_new_friend(msg)
    }

    ///添加群成员
    pub fn add_chatroom_member(msg: MemberMgmt) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.add_chatroom_member(msg)
    }

    /// 邀请群成员
    pub fn invite_chatroom_member(msg: MemberMgmt) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.invite_chatroom_member(msg)
    }

    ///删除群成员（踢人）
    pub fn delete_chatroom_member(msg: MemberMgmt) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.delete_chatroom_member(msg)
    }


    ///  撤回消息
    pub fn revoke_msg(id: u64) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.revoke_msg(id)
    }

    /// 查询群成员
    pub fn query_room_member(room_id: String) -> anyhow::Result<Option<Vec<RoomMember>>> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.query_room_member(room_id)
    }


    ///刷新朋友圈
    pub fn refresh_pyq(id: u64) -> anyhow::Result<bool> {
        let wechat = WCFERRY.get().ok_or(anyhow!("wechat error"))?;
        wechat.refresh_pyq(id)
    }
}