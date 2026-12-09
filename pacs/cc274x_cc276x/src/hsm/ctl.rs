#[doc = "Register `CTL` reader"]
pub type R = crate::R<CtlSpec>;
#[doc = "Register `CTL` writer"]
pub type W = crate::W<CtlSpec>;
#[doc = "Soft Reset Request. Writing 1 to this bit requests soft reset, writing 0 has no effect. This bit autoclears once softreset is done\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swrst {
    #[doc = "1: Request Reset"]
    Req = 1,
    #[doc = "0: Reset Done"]
    Done = 0,
}
impl From<Swrst> for bool {
    #[inline(always)]
    fn from(variant: Swrst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SWRST` reader - Soft Reset Request. Writing 1 to this bit requests soft reset, writing 0 has no effect. This bit autoclears once softreset is done"]
pub type SwrstR = crate::BitReader<Swrst>;
impl SwrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Swrst {
        match self.bits {
            true => Swrst::Req,
            false => Swrst::Done,
        }
    }
    #[doc = "Request Reset"]
    #[inline(always)]
    pub fn is_req(&self) -> bool {
        *self == Swrst::Req
    }
    #[doc = "Reset Done"]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == Swrst::Done
    }
}
#[doc = "Field `SWRST` writer - Soft Reset Request. Writing 1 to this bit requests soft reset, writing 0 has no effect. This bit autoclears once softreset is done"]
pub type SwrstW<'a, REG> = crate::BitWriter<'a, REG, Swrst>;
impl<'a, REG> SwrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Request Reset"]
    #[inline(always)]
    pub fn req(self) -> &'a mut crate::W<REG> {
        self.variant(Swrst::Req)
    }
    #[doc = "Reset Done"]
    #[inline(always)]
    pub fn done(self) -> &'a mut crate::W<REG> {
        self.variant(Swrst::Done)
    }
}
#[doc = "PKA Abort. Writing 1 to this bit requests PKA Abort, writing 0 has no effect\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pkabort {
    #[doc = "1: Request PKA Abort"]
    Req = 1,
}
impl From<Pkabort> for bool {
    #[inline(always)]
    fn from(variant: Pkabort) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PKABORT` writer - PKA Abort. Writing 1 to this bit requests PKA Abort, writing 0 has no effect"]
pub type PkabortW<'a, REG> = crate::BitWriter<'a, REG, Pkabort>;
impl<'a, REG> PkabortW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Request PKA Abort"]
    #[inline(always)]
    pub fn req(self) -> &'a mut crate::W<REG> {
        self.variant(Pkabort::Req)
    }
}
#[doc = "OTP Event Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Otpevten {
    #[doc = "1: OTP Event Enable"]
    En = 1,
    #[doc = "0: OTP Event Disable"]
    Dis = 0,
}
impl From<Otpevten> for bool {
    #[inline(always)]
    fn from(variant: Otpevten) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OTPEVTEN` reader - OTP Event Enable"]
pub type OtpevtenR = crate::BitReader<Otpevten>;
impl OtpevtenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Otpevten {
        match self.bits {
            true => Otpevten::En,
            false => Otpevten::Dis,
        }
    }
    #[doc = "OTP Event Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Otpevten::En
    }
    #[doc = "OTP Event Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Otpevten::Dis
    }
}
#[doc = "Field `OTPEVTEN` writer - OTP Event Enable"]
pub type OtpevtenW<'a, REG> = crate::BitWriter<'a, REG, Otpevten>;
impl<'a, REG> OtpevtenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "OTP Event Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Otpevten::En)
    }
    #[doc = "OTP Event Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Otpevten::Dis)
    }
}
#[doc = "OTP Event Clear\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Otpevtclr {
    #[doc = "1: Request PKA Abort"]
    Clr = 1,
}
impl From<Otpevtclr> for bool {
    #[inline(always)]
    fn from(variant: Otpevtclr) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OTPEVTCLR` writer - OTP Event Clear"]
pub type OtpevtclrW<'a, REG> = crate::BitWriter<'a, REG, Otpevtclr>;
impl<'a, REG> OtpevtclrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Request PKA Abort"]
    #[inline(always)]
    pub fn clr(self) -> &'a mut crate::W<REG> {
        self.variant(Otpevtclr::Clr)
    }
}
#[doc = "OTP Event Status.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Otpevtst {
    #[doc = "1: OTP Start"]
    Start = 1,
    #[doc = "0: OTP Done"]
    Done = 0,
}
impl From<Otpevtst> for bool {
    #[inline(always)]
    fn from(variant: Otpevtst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OTPEVTST` reader - OTP Event Status."]
pub type OtpevtstR = crate::BitReader<Otpevtst>;
impl OtpevtstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Otpevtst {
        match self.bits {
            true => Otpevtst::Start,
            false => Otpevtst::Done,
        }
    }
    #[doc = "OTP Start"]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == Otpevtst::Start
    }
    #[doc = "OTP Done"]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == Otpevtst::Done
    }
}
#[doc = "Field `OTPBUSY` reader - OTP Busy. OTP contoller is busy"]
pub type OtpbusyR = crate::BitReader;
#[doc = "DMA Firewall Disable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dmafwdis {
    #[doc = "1: DMA Firewall Disabled"]
    Dis = 1,
    #[doc = "0: DMA Firewall Enabled"]
    En = 0,
}
impl From<Dmafwdis> for bool {
    #[inline(always)]
    fn from(variant: Dmafwdis) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `DMAFWDIS` reader - DMA Firewall Disable"]
pub type DmafwdisR = crate::BitReader<Dmafwdis>;
impl DmafwdisR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Dmafwdis {
        match self.bits {
            true => Dmafwdis::Dis,
            false => Dmafwdis::En,
        }
    }
    #[doc = "DMA Firewall Disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Dmafwdis::Dis
    }
    #[doc = "DMA Firewall Enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Dmafwdis::En
    }
}
#[doc = "Field `DMAFWDIS` writer - DMA Firewall Disable"]
pub type DmafwdisW<'a, REG> = crate::BitWriter<'a, REG, Dmafwdis>;
impl<'a, REG> DmafwdisW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "DMA Firewall Disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Dmafwdis::Dis)
    }
    #[doc = "DMA Firewall Enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Dmafwdis::En)
    }
}
#[doc = "Refresher Marker. Trigger writting refresh marker. This bit is auto cleared when programming is done\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refmark {
    #[doc = "1: Trigger/Busy"]
    Trg = 1,
    #[doc = "0: Done"]
    Done = 0,
}
impl From<Refmark> for bool {
    #[inline(always)]
    fn from(variant: Refmark) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `REFMARK` reader - Refresher Marker. Trigger writting refresh marker. This bit is auto cleared when programming is done"]
pub type RefmarkR = crate::BitReader<Refmark>;
impl RefmarkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Refmark {
        match self.bits {
            true => Refmark::Trg,
            false => Refmark::Done,
        }
    }
    #[doc = "Trigger/Busy"]
    #[inline(always)]
    pub fn is_trg(&self) -> bool {
        *self == Refmark::Trg
    }
    #[doc = "Done"]
    #[inline(always)]
    pub fn is_done(&self) -> bool {
        *self == Refmark::Done
    }
}
#[doc = "Field `REFMARK` writer - Refresher Marker. Trigger writting refresh marker. This bit is auto cleared when programming is done"]
pub type RefmarkW<'a, REG> = crate::BitWriter<'a, REG, Refmark>;
impl<'a, REG> RefmarkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger/Busy"]
    #[inline(always)]
    pub fn trg(self) -> &'a mut crate::W<REG> {
        self.variant(Refmark::Trg)
    }
    #[doc = "Done"]
    #[inline(always)]
    pub fn done(self) -> &'a mut crate::W<REG> {
        self.variant(Refmark::Done)
    }
}
#[doc = "Force Reset.Asserts reset. This bit is not self clearing\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frst {
    #[doc = "1: Assert"]
    Asrt = 1,
    #[doc = "0: Dassert"]
    Dasrt = 0,
}
impl From<Frst> for bool {
    #[inline(always)]
    fn from(variant: Frst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `FRST` reader - Force Reset.Asserts reset. This bit is not self clearing"]
pub type FrstR = crate::BitReader<Frst>;
impl FrstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Frst {
        match self.bits {
            true => Frst::Asrt,
            false => Frst::Dasrt,
        }
    }
    #[doc = "Assert"]
    #[inline(always)]
    pub fn is_asrt(&self) -> bool {
        *self == Frst::Asrt
    }
    #[doc = "Dassert"]
    #[inline(always)]
    pub fn is_dasrt(&self) -> bool {
        *self == Frst::Dasrt
    }
}
#[doc = "Field `FRST` writer - Force Reset.Asserts reset. This bit is not self clearing"]
pub type FrstW<'a, REG> = crate::BitWriter<'a, REG, Frst>;
impl<'a, REG> FrstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Assert"]
    #[inline(always)]
    pub fn asrt(self) -> &'a mut crate::W<REG> {
        self.variant(Frst::Asrt)
    }
    #[doc = "Dassert"]
    #[inline(always)]
    pub fn dasrt(self) -> &'a mut crate::W<REG> {
        self.variant(Frst::Dasrt)
    }
}
#[doc = "Autoidle control. When 0, forces clock to be provided to EIP130.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autoidle {
    #[doc = "1: Autoidle enabled"]
    En = 1,
    #[doc = "0: Autoidle disabled"]
    Dis = 0,
}
impl From<Autoidle> for bool {
    #[inline(always)]
    fn from(variant: Autoidle) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOIDLE` reader - Autoidle control. When 0, forces clock to be provided to EIP130."]
pub type AutoidleR = crate::BitReader<Autoidle>;
impl AutoidleR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Autoidle {
        match self.bits {
            true => Autoidle::En,
            false => Autoidle::Dis,
        }
    }
    #[doc = "Autoidle enabled"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Autoidle::En
    }
    #[doc = "Autoidle disabled"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Autoidle::Dis
    }
}
#[doc = "Field `AUTOIDLE` writer - Autoidle control. When 0, forces clock to be provided to EIP130."]
pub type AutoidleW<'a, REG> = crate::BitWriter<'a, REG, Autoidle>;
impl<'a, REG> AutoidleW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Autoidle enabled"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Autoidle::En)
    }
    #[doc = "Autoidle disabled"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Autoidle::Dis)
    }
}
#[doc = "AUTOIDLE lock. Sets sticky '0' lock for CTL.AUTOIDLE\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Idleunlk {
    #[doc = "1: Unlock"]
    Unlock = 1,
    #[doc = "0: Lock"]
    Lock = 0,
}
impl From<Idleunlk> for bool {
    #[inline(always)]
    fn from(variant: Idleunlk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `IDLEUNLK` reader - AUTOIDLE lock. Sets sticky '0' lock for CTL.AUTOIDLE"]
pub type IdleunlkR = crate::BitReader<Idleunlk>;
impl IdleunlkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Idleunlk {
        match self.bits {
            true => Idleunlk::Unlock,
            false => Idleunlk::Lock,
        }
    }
    #[doc = "Unlock"]
    #[inline(always)]
    pub fn is_unlock(&self) -> bool {
        *self == Idleunlk::Unlock
    }
    #[doc = "Lock"]
    #[inline(always)]
    pub fn is_lock(&self) -> bool {
        *self == Idleunlk::Lock
    }
}
#[doc = "Field `IDLEUNLK` writer - AUTOIDLE lock. Sets sticky '0' lock for CTL.AUTOIDLE"]
pub type IdleunlkW<'a, REG> = crate::BitWriter<'a, REG, Idleunlk>;
impl<'a, REG> IdleunlkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Unlock"]
    #[inline(always)]
    pub fn unlock(self) -> &'a mut crate::W<REG> {
        self.variant(Idleunlk::Unlock)
    }
    #[doc = "Lock"]
    #[inline(always)]
    pub fn lock(self) -> &'a mut crate::W<REG> {
        self.variant(Idleunlk::Lock)
    }
}
#[doc = "CPUID Select. Selects between ROMFW CPUID and Application CPUID\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cpuidsel {
    #[doc = "1: Assert"]
    Romid = 1,
    #[doc = "0: Dassert"]
    Appid = 0,
}
impl From<Cpuidsel> for bool {
    #[inline(always)]
    fn from(variant: Cpuidsel) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CPUIDSEL` reader - CPUID Select. Selects between ROMFW CPUID and Application CPUID"]
pub type CpuidselR = crate::BitReader<Cpuidsel>;
impl CpuidselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cpuidsel {
        match self.bits {
            true => Cpuidsel::Romid,
            false => Cpuidsel::Appid,
        }
    }
    #[doc = "Assert"]
    #[inline(always)]
    pub fn is_romid(&self) -> bool {
        *self == Cpuidsel::Romid
    }
    #[doc = "Dassert"]
    #[inline(always)]
    pub fn is_appid(&self) -> bool {
        *self == Cpuidsel::Appid
    }
}
#[doc = "Field `CPUIDSEL` writer - CPUID Select. Selects between ROMFW CPUID and Application CPUID"]
pub type CpuidselW<'a, REG> = crate::BitWriter<'a, REG, Cpuidsel>;
impl<'a, REG> CpuidselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Assert"]
    #[inline(always)]
    pub fn romid(self) -> &'a mut crate::W<REG> {
        self.variant(Cpuidsel::Romid)
    }
    #[doc = "Dassert"]
    #[inline(always)]
    pub fn appid(self) -> &'a mut crate::W<REG> {
        self.variant(Cpuidsel::Appid)
    }
}
#[doc = "CPUID Lock. Sets sticky '0' lock for CTL.CPUIDSEL\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cpuidunlk {
    #[doc = "1: Unlock"]
    Unlock = 1,
    #[doc = "0: Lock"]
    Lock = 0,
}
impl From<Cpuidunlk> for bool {
    #[inline(always)]
    fn from(variant: Cpuidunlk) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CPUIDUNLK` reader - CPUID Lock. Sets sticky '0' lock for CTL.CPUIDSEL"]
pub type CpuidunlkR = crate::BitReader<Cpuidunlk>;
impl CpuidunlkR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cpuidunlk {
        match self.bits {
            true => Cpuidunlk::Unlock,
            false => Cpuidunlk::Lock,
        }
    }
    #[doc = "Unlock"]
    #[inline(always)]
    pub fn is_unlock(&self) -> bool {
        *self == Cpuidunlk::Unlock
    }
    #[doc = "Lock"]
    #[inline(always)]
    pub fn is_lock(&self) -> bool {
        *self == Cpuidunlk::Lock
    }
}
#[doc = "Field `CPUIDUNLK` writer - CPUID Lock. Sets sticky '0' lock for CTL.CPUIDSEL"]
pub type CpuidunlkW<'a, REG> = crate::BitWriter<'a, REG, Cpuidunlk>;
impl<'a, REG> CpuidunlkW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Unlock"]
    #[inline(always)]
    pub fn unlock(self) -> &'a mut crate::W<REG> {
        self.variant(Cpuidunlk::Unlock)
    }
    #[doc = "Lock"]
    #[inline(always)]
    pub fn lock(self) -> &'a mut crate::W<REG> {
        self.variant(Cpuidunlk::Lock)
    }
}
impl R {
    #[doc = "Bit 0 - Soft Reset Request. Writing 1 to this bit requests soft reset, writing 0 has no effect. This bit autoclears once softreset is done"]
    #[inline(always)]
    pub fn swrst(&self) -> SwrstR {
        SwrstR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - OTP Event Enable"]
    #[inline(always)]
    pub fn otpevten(&self) -> OtpevtenR {
        OtpevtenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - OTP Event Status."]
    #[inline(always)]
    pub fn otpevtst(&self) -> OtpevtstR {
        OtpevtstR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - OTP Busy. OTP contoller is busy"]
    #[inline(always)]
    pub fn otpbusy(&self) -> OtpbusyR {
        OtpbusyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - DMA Firewall Disable"]
    #[inline(always)]
    pub fn dmafwdis(&self) -> DmafwdisR {
        DmafwdisR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Refresher Marker. Trigger writting refresh marker. This bit is auto cleared when programming is done"]
    #[inline(always)]
    pub fn refmark(&self) -> RefmarkR {
        RefmarkR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 9 - Force Reset.Asserts reset. This bit is not self clearing"]
    #[inline(always)]
    pub fn frst(&self) -> FrstR {
        FrstR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Autoidle control. When 0, forces clock to be provided to EIP130."]
    #[inline(always)]
    pub fn autoidle(&self) -> AutoidleR {
        AutoidleR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - AUTOIDLE lock. Sets sticky '0' lock for CTL.AUTOIDLE"]
    #[inline(always)]
    pub fn idleunlk(&self) -> IdleunlkR {
        IdleunlkR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 30 - CPUID Select. Selects between ROMFW CPUID and Application CPUID"]
    #[inline(always)]
    pub fn cpuidsel(&self) -> CpuidselR {
        CpuidselR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - CPUID Lock. Sets sticky '0' lock for CTL.CPUIDSEL"]
    #[inline(always)]
    pub fn cpuidunlk(&self) -> CpuidunlkR {
        CpuidunlkR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Soft Reset Request. Writing 1 to this bit requests soft reset, writing 0 has no effect. This bit autoclears once softreset is done"]
    #[inline(always)]
    pub fn swrst(&mut self) -> SwrstW<'_, CtlSpec> {
        SwrstW::new(self, 0)
    }
    #[doc = "Bit 1 - PKA Abort. Writing 1 to this bit requests PKA Abort, writing 0 has no effect"]
    #[inline(always)]
    pub fn pkabort(&mut self) -> PkabortW<'_, CtlSpec> {
        PkabortW::new(self, 1)
    }
    #[doc = "Bit 2 - OTP Event Enable"]
    #[inline(always)]
    pub fn otpevten(&mut self) -> OtpevtenW<'_, CtlSpec> {
        OtpevtenW::new(self, 2)
    }
    #[doc = "Bit 3 - OTP Event Clear"]
    #[inline(always)]
    pub fn otpevtclr(&mut self) -> OtpevtclrW<'_, CtlSpec> {
        OtpevtclrW::new(self, 3)
    }
    #[doc = "Bit 6 - DMA Firewall Disable"]
    #[inline(always)]
    pub fn dmafwdis(&mut self) -> DmafwdisW<'_, CtlSpec> {
        DmafwdisW::new(self, 6)
    }
    #[doc = "Bit 7 - Refresher Marker. Trigger writting refresh marker. This bit is auto cleared when programming is done"]
    #[inline(always)]
    pub fn refmark(&mut self) -> RefmarkW<'_, CtlSpec> {
        RefmarkW::new(self, 7)
    }
    #[doc = "Bit 9 - Force Reset.Asserts reset. This bit is not self clearing"]
    #[inline(always)]
    pub fn frst(&mut self) -> FrstW<'_, CtlSpec> {
        FrstW::new(self, 9)
    }
    #[doc = "Bit 10 - Autoidle control. When 0, forces clock to be provided to EIP130."]
    #[inline(always)]
    pub fn autoidle(&mut self) -> AutoidleW<'_, CtlSpec> {
        AutoidleW::new(self, 10)
    }
    #[doc = "Bit 11 - AUTOIDLE lock. Sets sticky '0' lock for CTL.AUTOIDLE"]
    #[inline(always)]
    pub fn idleunlk(&mut self) -> IdleunlkW<'_, CtlSpec> {
        IdleunlkW::new(self, 11)
    }
    #[doc = "Bit 30 - CPUID Select. Selects between ROMFW CPUID and Application CPUID"]
    #[inline(always)]
    pub fn cpuidsel(&mut self) -> CpuidselW<'_, CtlSpec> {
        CpuidselW::new(self, 30)
    }
    #[doc = "Bit 31 - CPUID Lock. Sets sticky '0' lock for CTL.CPUIDSEL"]
    #[inline(always)]
    pub fn cpuidunlk(&mut self) -> CpuidunlkW<'_, CtlSpec> {
        CpuidunlkW::new(self, 31)
    }
}
#[doc = "Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`ctl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CtlSpec;
impl crate::RegisterSpec for CtlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ctl::R`](R) reader structure"]
impl crate::Readable for CtlSpec {}
#[doc = "`write(|w| ..)` method takes [`ctl::W`](W) writer structure"]
impl crate::Writable for CtlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CTL to value 0x8000_0c00"]
impl crate::Resettable for CtlSpec {
    const RESET_VALUE: u32 = 0x8000_0c00;
}
