//! Yönetici kopyasının çıkış kodu. Yazan ve okuyan aynı yerde durur ki iki taraf ayrışmasın.
//!
//! Son 8 bit görevin sonucudur. Üstündeki bitler, istekteki sırasıyla, hangi öğelerin yeniden
//! başlatınca tamamlanacağını söyler: Windows bunu yalnızca değişikliği yapan sürece bildirir.

/// Görev tamamlandı. Tek tek sonuçları ana uygulama yeniden okuyarak görür.
pub const DONE: u32 = 0;
/// Windows'a ulaşılamadı; hiçbir şey değişmedi.
pub const UNREADABLE: u32 = 1;
/// İstek bozuktu; hiçbir şey değişmedi.
pub const INVALID_REQUEST: u32 = 2;

const RESULT_BITS: usize = 8;
/// İşaretli kodun `i32` olarak da artı kalması için en üst bit kullanılmaz.
pub const MAX_ITEMS: usize = 23;

/// `restart`: istekteki sırayla, öğe yeniden başlatma bekliyor mu?
pub fn done(restart: &[bool]) -> u32 {
    restart
        .iter()
        .take(MAX_ITEMS)
        .enumerate()
        .filter(|(_, needed)| **needed)
        .fold(DONE, |code, (index, _)| code | 1 << (RESULT_BITS + index))
}

pub fn needs_restart(code: u32, index: usize) -> bool {
    let result = code & ((1 << RESULT_BITS) - 1);
    result == DONE && index < MAX_ITEMS && code >> (RESULT_BITS + index) & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restart_flags_round_trip() {
        let code = done(&[false, true, false, true]);
        let flags: Vec<bool> = (0..5).map(|index| needs_restart(code, index)).collect();
        assert_eq!(flags, [false, true, false, true, false]);
        assert_eq!(done(&[false, false]), DONE);
    }

    #[test]
    fn other_codes_carry_no_restart_flags() {
        // 259: Windows'un "süreç hâlâ çalışıyor" kodu.
        for code in [UNREADABLE, INVALID_REQUEST, 259] {
            assert!((0..32).all(|index| !needs_restart(code, index)), "{code}");
        }
    }

    #[test]
    fn codes_survive_the_signed_exit_code() {
        assert!(i32::try_from(done(&[true; 40])).is_ok());
    }
}
