/// Native dialogs, not PowerShell or a WebView. The editable path remains a fallback.
pub fn pick(save: bool, filter: &str, suggested: &str) -> Result<Option<String>, String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Controls::Dialogs::*;
        let mut file = vec![0u16; 32768];
        for (slot, ch) in file.iter_mut().zip(suggested.encode_utf16()) {
            *slot = ch;
        }
        let filter: Vec<u16> = filter.encode_utf16().chain([0, 0]).collect();
        let mut info: OPENFILENAMEW = unsafe { std::mem::zeroed() };
        info.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
        info.lpstrFilter = filter.as_ptr();
        info.lpstrFile = file.as_mut_ptr();
        info.nMaxFile = file.len() as u32;
        info.Flags = OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_PATHMUSTEXIST
            | if save {
                OFN_OVERWRITEPROMPT
            } else {
                OFN_FILEMUSTEXIST
            };
        let ok = unsafe {
            if save {
                GetSaveFileNameW(&mut info)
            } else {
                GetOpenFileNameW(&mut info)
            }
        };
        if ok != 0 {
            let end = file.iter().position(|ch| *ch == 0).unwrap_or(file.len());
            return Ok(Some(String::from_utf16_lossy(&file[..end])));
        }
        let error = unsafe { CommDlgExtendedError() };
        if error != 0 {
            return Err(format!("无法打开文件对话框（{error}）。也可直接填写路径。"));
        }
        Ok(None)
    }
    #[cfg(not(windows))]
    {
        let _ = (save, filter, suggested);
        Err("当前平台请填写文件绝对路径。".into())
    }
}

pub const PACK_FILTER: &str = "EAC 整合包清单\0*.eacpack.json;*.eacpack;*.json\0";
pub const IMAGE_FILTER: &str =
    "头像图片（PNG / JPG / WebP / GIF）\0*.png;*.jpg;*.jpeg;*.webp;*.gif\0";

pub fn system_reduced_motion() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION,
        };
        let mut animations: i32 = 1;
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                (&mut animations as *mut i32).cast(),
                0,
            )
        };
        ok != 0 && animations == 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}
