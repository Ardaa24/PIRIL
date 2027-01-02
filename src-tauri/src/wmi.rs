//! Yerel WMI (Windows'un sistem bilgisi arayüzü) sorguları. Yalnızca okur.
//! Çağıran thread'de COM açık olmalıdır.

use windows::Win32::Foundation::ERROR_INVALID_DATA;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
    RPC_C_IMP_LEVEL_IMPERSONATE,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::System::Wmi::{
    IWbemClassObject, IWbemContext, IWbemLocator, WBEM_FLAG_FORWARD_ONLY,
    WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE, WbemLocator,
};
use windows::core::{BSTR, HSTRING, Result};

/// NTLM kimlik doğrulama ve yetkilendirme yok: Yerel WMI için önerilen değerler.
const RPC_C_AUTHN_WINNT: u32 = 10;
const RPC_C_AUTHZ_NONE: u32 = 0;

/// Sorguyu çalıştırır ve her satırı `read` ile çevirir.
pub fn query<T>(
    namespace: &str,
    wql: &str,
    mut read: impl FnMut(&Row) -> Result<T>,
) -> Result<Vec<T>> {
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let services = locator.ConnectServer(
            &BSTR::from(namespace),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None::<&IWbemContext>,
        )?;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;

        let rows = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from(wql),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None::<&IWbemContext>,
        )?;

        let mut items = Vec::new();
        loop {
            let mut row = [None];
            let mut returned = 0;
            rows.Next(WBEM_INFINITE, &mut row, &mut returned).ok()?;
            let Some(object) = row[0].take() else {
                break;
            };
            items.push(read(&Row(object))?);
        }
        Ok(items)
    }
}

/// Sorgu sonucundaki bir satır.
pub struct Row(IWbemClassObject);

impl Row {
    pub fn number(&self, property: &str) -> Result<u32> {
        u32::try_from(&self.get(property)?)
    }

    /// 64 bitlik sayı. WMI bunları sayı olarak değil metin olarak verir.
    pub fn big_number(&self, property: &str) -> Result<u64> {
        self.text(property)?
            .parse()
            .map_err(|_| ERROR_INVALID_DATA.to_hresult().into())
    }

    pub fn text(&self, property: &str) -> Result<String> {
        Ok(BSTR::try_from(&self.get(property)?)?.to_string())
    }

    fn get(&self, property: &str) -> Result<VARIANT> {
        let mut value = VARIANT::default();
        unsafe {
            self.0
                .Get(&HSTRING::from(property), 0, &mut value, None, None)?;
        }
        Ok(value)
    }
}
