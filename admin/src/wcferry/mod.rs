use anyhow::anyhow;
use libloading::{Library, Symbol};
use log::{debug, error, info, warn};
use nng::options::{Options, RecvTimeout, SendTimeout};
use prost::Message;
use reqwest::blocking::Client;
use rust_embed::RustEmbed;
use std::io::Write;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, SyncSender},
    Arc,
};
use std::{
    env,
    thread::{self, sleep},
    time::Duration,
};
use tempfile::NamedTempFile;

const CMD_URL: &str = "tcp://127.0.0.1:10086";
const MSG_URL: &str = "tcp://127.0.0.1:10087";

pub mod roomdata;
pub mod wcf;
pub mod util;


use crate::config::app_config::CONFIG;
use wcf::{request::Msg as ReqMsg, response::Msg as RspMsg, Functions, WxMsg};

#[macro_export]
macro_rules! create_request {
    ($func:expr) => {
        wcf::Request {
            func: $func.into(),
            msg: None,
        }
    };
    ($func:expr, $msg:expr) => {
        wcf::Request {
            func: $func.into(),
            msg: Some($msg),
        }
    };
}

#[macro_export]
macro_rules! try_cmd {
    ($expr:expr, $err_msg:expr) => {
        match $expr {
            Ok(val) => val,
            Err(e) => {
                error!("{}: {:?}", $err_msg, e);
                return Err( anyhow::anyhow!("{}{}",$err_msg,e));
            }
        }
    };
}

#[macro_export]
macro_rules! process_response {
    ($rsp:expr, Status $expected:expr, $err_msg:expr) => {
        match $rsp {
            Some(RspMsg::Status(status)) => Ok(status == $expected),
            _ => {
                log::error!("{}", $err_msg);
                Err( anyhow::anyhow!("{}",$err_msg))
            }
        }
    };
    ($rsp:expr, $msg_variant:ident, $err_msg:expr) => {
        match $rsp {
            Some(RspMsg::$msg_variant(data)) => Ok(data),
            _ => {
                log::error!("{}", $err_msg);
               Err( anyhow::anyhow!("{}",$err_msg))
            }
        }
    };
}

#[macro_export]
macro_rules! execute_wcf_command {
    ($self:ident, $func:expr, $msg_variant:ident, $desc:expr) => {{
        let req = create_request!($func);
        let rsp = try_cmd!($self.send_cmd(req), $desc.to_owned() + "命令发送失败");
        process_response!(rsp, $msg_variant, $desc.to_owned() + "失败")
    }};
    ($self:ident, $func:expr, $msg:expr, $msg_variant:ident, $desc:expr) => {{
        let req = create_request!($func, $msg);
        let rsp = try_cmd!($self.send_cmd(req), $desc.to_owned() + "命令发送失败");
        process_response!(rsp, $msg_variant, $desc.to_owned() + "失败")
    }};
    ($self:ident, $func:expr, Status $expected_val:expr, $desc:expr) => {{
        let req = create_request!($func);
        let rsp = try_cmd!($self.send_cmd(req), $desc.to_owned() + "命令发送失败");
        process_response!(rsp, Status $expected_val, $desc.to_owned() + "失败")
    }};
    ($self:ident, $func:expr, $msg:expr, Status $expected_val:expr, $desc:expr) => {{
        let req = create_request!($func, $msg);
        let rsp = try_cmd!($self.send_cmd(req), $desc.to_owned() + "命令发送失败");
        process_response!(rsp, Status $expected_val, $desc.to_owned() + "失败")
    }};
}

pub struct RoomMember {
    /// 微信ID
    pub wxid: String,
    /// 群内昵称
    pub name: String,
    pub state: i32,
}

#[derive(serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct SelfInfo {
    /// 微信ID
    pub wxid: String,
    /// 昵称
    pub name: String,
    /// 手机号
    pub mobile: String,
    /// 文件/图片等父路径
    pub home: String,
    /// 小头像
    pub small_head_url: Option<String>,
    /// 大头像
    pub big_head_url: Option<String>,
}

#[derive(RustEmbed)]
#[folder = "src/wcferry/lib"]  // 将 DLL 存放在某个文件夹下
#[include("*.dll")]
struct Asset;


#[derive(Debug)]
pub struct WeChat {
    pub dll: Arc<Library>,
    pub listening: Arc<AtomicBool>,
    pub cmd_socket: nng::Socket,
    pub msg_socket: Option<nng::Socket>,
}

impl Clone for WeChat {
    fn clone(&self) -> Self {
        WeChat {
            dll: Arc::clone(&self.dll),
            listening: Arc::clone(&self.listening),
            cmd_socket: self.cmd_socket.clone(),
            msg_socket: self.msg_socket.clone(),
        }
    }
}

// impl Default for WeChat {
//     fn default() ->  {
//          WeChat::new(false, "".to_string())
//     }
// }

impl WeChat {
    pub fn new(debug: bool, cburl: String) -> anyhow::Result<Self> {
        let path = &CONFIG.wcferry;
        let dll_path = env::current_dir()?.join(&path.path);
        let library = unsafe { Library::new(dll_path)? };
        let _ = WeChat::start(&library, debug)?;
        let cmd_socket = WeChat::connect(CMD_URL)?;
        let mut wc = WeChat {
            dll: Arc::new(library),
            listening: Arc::new(AtomicBool::new(false)),
            cmd_socket,
            msg_socket: None,
        };
        info!("等待微信登录...");
        while !wc.clone().is_login()? {
            sleep(Duration::from_secs(1));
        }
        let _ = wc.enable_recv_msg(cburl)?;
        Ok(wc)
    }

    fn start(dll: &Library, debug: bool) -> anyhow::Result<()> {
        type WxInitSDK = unsafe extern "C" fn(bool, i32) -> i32;
        let wx_init_sdk: Symbol<WxInitSDK> = unsafe { dll.get(b"WxInitSDK")? };

        let port = 10086;
        let result = unsafe { wx_init_sdk(debug, port) };
        if result != 0 {
            return Err(anyhow::anyhow!("WxInitSDK returned {}", result));
        }
        Ok(())
    }

    fn connect(url: &str) -> anyhow::Result<nng::Socket> {
        let socket = nng::Socket::new(nng::Protocol::Pair1)?;
        //let client = try_cmd!(nng::Socket::new(nng::Protocol::Pair1), "Socket 创建失败");
        socket.set_opt::<RecvTimeout>(Some(Duration::from_millis(5000)))?;
        // try_cmd!(
        //     client.set_opt::<RecvTimeout>(Some(Duration::from_millis(5000))),
        //     "接收超时设置失败"
        // );
        socket.set_opt::<SendTimeout>(Some(Duration::from_millis(5000)))?;
        /*try_cmd!(
            client.set_opt::<SendTimeout>(Some(Duration::from_millis(5000))),
            "发送超时设置失败"
        );*/
        socket.dial(url)?;
        //try_cmd!(client.dial(url), "连接服务失败");
        Ok(socket)
    }

    pub fn stop(&mut self) -> anyhow::Result<()> {
        if self.listening.load(Ordering::Relaxed) {
            let _ = self.disable_recv_msg()?;
            self.listening.store(false, Ordering::Relaxed);
        }
        self.cmd_socket.close();

        type WxDestroySDK = unsafe extern "C" fn() -> i32;
        let wx_destroy_sdk: Symbol<WxDestroySDK> = unsafe { self.dll.get(b"WxDestroySDK")? };

        let result = unsafe { wx_destroy_sdk() };
        if result != 0 {
            return Err(anyhow::anyhow!("WxDestroySDK returned {}", result));
        }
        debug!("服务已停止: {}", CMD_URL);
        Ok(())
    }

    fn send_cmd(&self, req: wcf::Request) -> anyhow::Result<Option<RspMsg>> {
        let mut buf = Vec::with_capacity(req.encoded_len());
        req.encode(&mut buf)?;
        let msg = nng::Message::from(&buf[..]);
        if let Err(e) = self.cmd_socket.send(msg) {
            debug!("{:?}",e.0);
            return Err(anyhow!(e.1));
        };

        let mut msg = self.cmd_socket.recv()?;
        let resp = wcf::Response::decode(&*msg)?;
        msg.clear();
        Ok(resp.msg)
    }

    pub fn is_login(&self) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncIsLogin, Status 1, "获取登录状态")
    }

    pub fn get_self_wxid(&self) -> anyhow::Result<String> {
        execute_wcf_command!(self, Functions::FuncGetSelfWxid, Str, "获取 wxid ")
    }

    pub fn get_user_info(&self) -> anyhow::Result<SelfInfo> {
        let user_info = execute_wcf_command!(self, Functions::FuncGetUserInfo, Ui, "获取用户信息")?;
        let mut self_info = SelfInfo {
            wxid: user_info.wxid.clone(),
            name: user_info.name,
            mobile: user_info.mobile,
            home: user_info.home,
            small_head_url: None,
            big_head_url: None,
        };
        let query = wcf::DbQuery {
            db: String::from("MicroMsg.db"),
            sql: format!("select * from ContactHeadImgUrl where usrName = '{}'", user_info.wxid),
        };
        let rows_result = execute_wcf_command!(
            self,
            Functions::FuncExecDbQuery,
            ReqMsg::Query(query),
            Rows,
            "查询用户头像信息"
        )?;
        let rows = rows_result.rows;
        if !rows.is_empty() {
            let row = rows.first().ok_or(anyhow::anyhow!("获取头像失败"))?;
            let fields = &row.fields;
            for field in fields.iter() {
                if field.column.eq("smallHeadImgUrl") {
                    let small_head_img_url = String::from_utf8(field.content.clone()).map_err(|e| anyhow!(format!("微信小头像解析失败: {}", e.to_string())))?;
                    self_info.small_head_url = Some(small_head_img_url);
                } else if field.column.eq("bigHeadImgUrl") {
                    let big_head_img_url = String::from_utf8(field.content.clone()).map_err(|e| anyhow!(format!("微信大头像解析失败: {}", e.to_string())))?;
                    self_info.big_head_url = Some(big_head_img_url);
                }
            }
        }

        Ok(self_info)
    }

    pub fn get_contacts(&self) -> anyhow::Result<wcf::RpcContacts> {
        execute_wcf_command!(self, Functions::FuncGetContacts, Contacts, "获取联系人列表")
    }

    pub fn get_dbs(&self) -> anyhow::Result<wcf::DbNames> {
        execute_wcf_command!(self, Functions::FuncGetDbNames, Dbs, "获取数据库名称")
    }

    pub fn get_tables(&self, db: String) -> anyhow::Result<wcf::DbTables> {
        execute_wcf_command!(self,Functions::FuncGetDbTables,ReqMsg::Str(db),Tables,"获取数据表")
    }

    pub fn enable_recv_msg(&mut self, cburl: String) -> anyhow::Result<bool> {
        fn listening_msg(wechat: &mut WeChat, tx: SyncSender<WxMsg>) {
            while wechat.listening.load(Ordering::Relaxed) {
                if let Some(sock) = wechat.msg_socket.take() {
                    match sock.recv() {
                        Ok(buf) => {
                            let rsp = match wcf::Response::decode(&*buf) {
                                Ok(rsp) => rsp,
                                Err(e) => {
                                    debug!("消息解码失败: {}", e);
                                    break;
                                }
                            };

                            if let Some(RspMsg::Wxmsg(msg)) = rsp.msg {
                                if let Err(e) = tx.send(msg) {
                                    error!("消息入队失败: {}", e);
                                };
                            } else {
                                warn!("获取消息失败: {:?}", rsp.msg);
                                break;
                            }
                        }
                        Err(nng::Error::TimedOut) => {
                            debug!("消息接收超时，继续等待...");
                            continue;
                        }
                        Err(e) => {
                            warn!("消息接收失败: {}", e);
                            break;
                        }
                    }
                }
            }
            let _ = wechat.disable_recv_msg();
        }

        fn forward_msg(wechat: &mut WeChat, cburl: String, rx: Receiver<WxMsg>) {
            let mut cb_client = None;
            if !cburl.is_empty() {
                cb_client = Some(Client::new());
            }
            while wechat.listening.load(Ordering::Relaxed) {
                match rx.recv() {
                    Ok(msg) => {
                        if let Some(client) = &cb_client {
                            match client.post(cburl.clone()).json(&msg).send() {
                                Ok(rsp) => {
                                    if !rsp.status().is_success() {
                                        error!("转发消息失败，状态码: {}", rsp.status().as_str());
                                    }
                                }
                                Err(e) => {
                                    error!("转发消息失败：{}", e);
                                }
                            }
                        } else {
                            info!("收到消息:\n{:?}", serde_json::to_string(&msg));
                        };
                    }
                    Err(e) => {
                        error!("消息出队失败: {}", e);
                    }
                }
            }
        }

        if self.listening.load(Ordering::Relaxed) {
            warn!("已经启用消息接收");
            return Ok(true);
        }

        let req = create_request!(Functions::FuncEnableRecvTxt, wcf::request::Msg::Flag(true));
        let rsp = self.send_cmd(req)?.ok_or(anyhow!("启用消息接收命令发送失败"))?;
        match rsp {
            RspMsg::Status(status) => {
                if status == 0 {
                    let (tx, rx) = mpsc::sync_channel::<WxMsg>(100);
                    self.msg_socket = Some(WeChat::connect(MSG_URL)?);
                    self.listening.store(true, Ordering::Relaxed);
                    let mut wc1 = self.clone();
                    let mut wc2 = self.clone();
                    thread::spawn(move || listening_msg(&mut wc1, tx));
                    thread::spawn(move || forward_msg(&mut wc2, cburl, rx));
                    Ok(true)
                } else {
                    error!("启用消息接收失败：{}", status);
                    Ok(false)
                }
            }
            _ => {
                Err(anyhow!("启用消息接收失败"))
            }
        }
    }

    pub fn disable_recv_msg(&mut self) -> anyhow::Result<i32> {
        if !self.listening.load(Ordering::Relaxed) {
            return Ok(0);
        }

        let req = create_request!(Functions::FuncDisableRecvTxt);
        let rsp = try_cmd!(self.send_cmd(req), "停止消息接收命令发送失败");
        match rsp {
            Some(rsp_msg) => {
                match rsp_msg {
                    RspMsg::Status(status) => {
                        // TODO: 处理状态码
                        if let Some(s) = self.msg_socket.take() { s.close() }
                        self.listening.store(false, Ordering::Relaxed);
                        Ok(status)
                    }
                    _ => {
                        Err(anyhow!("停止消息接收失败" ))
                    }
                }
            }
            None => {
                Err(anyhow!("停止消息发送失败" ))
            }
        }
    }

    pub fn get_msg_types(&self) -> anyhow::Result<wcf::MsgTypes> {
        execute_wcf_command!(self, Functions::FuncGetMsgTypes, Types, "获取消息类型")
    }

    pub fn refresh_pyq(&self, id: u64) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncRefreshPyq, ReqMsg::Ui64(id), Status 0, "刷新朋友圈")
    }

    pub fn send_text(&self, text: wcf::TextMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncSendTxt, ReqMsg::Txt(text), Status 0, "发送文本消息")
    }

    pub fn send_image(&self, img: wcf::PathMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncSendImg, ReqMsg::File(img), Status 0, "发送图片消息")
    }

    pub fn send_file(&self, file: wcf::PathMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncSendFile, ReqMsg::File(file), Status 0, "发送文件消息")
    }

    pub fn send_rich_text(&self, msg: wcf::RichText) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncSendRichTxt, ReqMsg::Rt(msg), Status 0, "发送卡片消息")
    }

    pub fn send_pat_msg(&self, msg: wcf::PatMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncSendPatMsg, ReqMsg::Pm(msg), Status 1, "发送拍一拍消息")
    }

    pub fn forward_msg(&self, msg: wcf::ForwardMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncForwardMsg, ReqMsg::Fm(msg), Status 1, "转发消息")
    }

    pub fn save_audio(&self, am: wcf::AudioMsg) -> anyhow::Result<String> {
        execute_wcf_command!(self,Functions::FuncGetAudioMsg,ReqMsg::Am(am),Str,"保存语音")
    }

    pub fn decrypt_image(&self, msg: wcf::DecPath) -> anyhow::Result<String> {
        execute_wcf_command!(self,Functions::FuncDecryptImage,ReqMsg::Dec(msg),Str,"解密图片")
    }

    pub fn download_attach(&self, msg: wcf::AttachMsg) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncDownloadAttach, ReqMsg::Att(msg), Status 0, "下载附件")
    }

    pub fn recv_transfer(&self, msg: wcf::Transfer) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncRecvTransfer, ReqMsg::Tf(msg), Status 1, "接收转账")
    }

    pub fn query_sql(&self, msg: wcf::DbQuery) -> anyhow::Result<wcf::DbRows> {
        execute_wcf_command!(self,Functions::FuncExecDbQuery,ReqMsg::Query(msg),Rows,"查询 SQL ")
    }

    pub fn accept_new_friend(&self, msg: wcf::Verification) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncAcceptFriend, ReqMsg::V(msg), Status 1, "通过好友申请")
    }

    pub fn add_chatroom_member(&self, msg: wcf::MemberMgmt) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncAddRoomMembers, ReqMsg::M(msg), Status 1, "添加群成员")
    }

    pub fn invite_chatroom_member(&self, msg: wcf::MemberMgmt) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncInvRoomMembers, ReqMsg::M(msg), Status 1, "邀请群成员")
    }

    pub fn delete_chatroom_member(&self, msg: wcf::MemberMgmt) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncDelRoomMembers, ReqMsg::M(msg), Status 1, "删除群成员")
    }

    pub fn revoke_msg(&self, id: u64) -> anyhow::Result<bool> {
        execute_wcf_command!(self, Functions::FuncRevokeMsg, ReqMsg::Ui64(id), Status 1, "撤回消息")
    }

    pub fn query_room_member(&self, room_id: String) -> anyhow::Result<Option<Vec<RoomMember>>> {
        let query = wcf::DbQuery {
            db: String::from("MicroMsg.db"),
            sql: format!("select * from ChatRoom where ChatRoomName = '{}'", &room_id),
        };
        let rows = execute_wcf_command!(self,Functions::FuncExecDbQuery,ReqMsg::Query(query),Rows,"查询群成员")?;
        let db_rows = rows.rows;
        if db_rows.is_empty() {
            return Ok(None);
        }
        let room_row = db_rows.first().ok_or(anyhow!("获取群聊索引失败"))?;
        let fields = &room_row.fields;
        for field in fields.iter() {
            if field.column.eq("RoomData") {
                let room_data = roomdata::RoomData::decode(field.content.as_slice())?;
                let mut members: Vec<RoomMember> = vec![];
                for member in room_data.members.into_iter() {
                    members.push(RoomMember {
                        wxid: member.wxid,
                        name: member.name,
                        state: member.state,
                    });
                }
                return Ok(Some(members));
            }
        }
        Ok(None)
    }
}
