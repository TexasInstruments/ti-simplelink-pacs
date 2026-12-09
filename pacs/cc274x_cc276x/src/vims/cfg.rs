#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 B2TRMC1 B2TRMC0 B3TRMC1 B3TRMC0 FLBLCK CFG\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    #[doc = "1: Configuration registers are open for writing"]
    Dis = 1,
    #[doc = "0: Configuration registers are locked for writing"]
    En = 0,
}
impl From<Lock> for bool {
    #[inline(always)]
    fn from(variant: Lock) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `LOCK` reader - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 B2TRMC1 B2TRMC0 B3TRMC1 B3TRMC0 FLBLCK CFG"]
pub type LockR = crate::BitReader<Lock>;
impl LockR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Lock {
        match self.bits {
            true => Lock::Dis,
            false => Lock::En,
        }
    }
    #[doc = "Configuration registers are open for writing"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Lock::Dis
    }
    #[doc = "Configuration registers are locked for writing"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Lock::En
    }
}
#[doc = "Field `LOCK` writer - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 B2TRMC1 B2TRMC0 B3TRMC1 B3TRMC0 FLBLCK CFG"]
pub type LockW<'a, REG> = crate::BitWriter<'a, REG, Lock>;
impl<'a, REG> LockW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Configuration registers are open for writing"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::Dis)
    }
    #[doc = "Configuration registers are locked for writing"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Lock::En)
    }
}
#[doc = "TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trmvlid {
    #[doc = "1: Valid"]
    Vlid = 1,
    #[doc = "0: Invalid"]
    Invlid = 0,
}
impl From<Trmvlid> for bool {
    #[inline(always)]
    fn from(variant: Trmvlid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TRMVLID` reader - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
pub type TrmvlidR = crate::BitReader<Trmvlid>;
impl TrmvlidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Trmvlid {
        match self.bits {
            true => Trmvlid::Vlid,
            false => Trmvlid::Invlid,
        }
    }
    #[doc = "Valid"]
    #[inline(always)]
    pub fn is_vlid(&self) -> bool {
        *self == Trmvlid::Vlid
    }
    #[doc = "Invalid"]
    #[inline(always)]
    pub fn is_invlid(&self) -> bool {
        *self == Trmvlid::Invlid
    }
}
#[doc = "Field `TRMVLID` writer - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
pub type TrmvlidW<'a, REG> = crate::BitWriter<'a, REG, Trmvlid>;
impl<'a, REG> TrmvlidW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Valid"]
    #[inline(always)]
    pub fn vlid(self) -> &'a mut crate::W<REG> {
        self.variant(Trmvlid::Vlid)
    }
    #[doc = "Invalid"]
    #[inline(always)]
    pub fn invlid(self) -> &'a mut crate::W<REG> {
        self.variant(Trmvlid::Invlid)
    }
}
#[doc = "This bit is used to enable flash test mode.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attest {
    #[doc = "1: Enable"]
    En = 1,
    #[doc = "0: Disable"]
    Dis = 0,
}
impl From<Attest> for bool {
    #[inline(always)]
    fn from(variant: Attest) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ATTEST` reader - This bit is used to enable flash test mode."]
pub type AttestR = crate::BitReader<Attest>;
impl AttestR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Attest {
        match self.bits {
            true => Attest::En,
            false => Attest::Dis,
        }
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Attest::En
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Attest::Dis
    }
}
#[doc = "Field `ATTEST` writer - This bit is used to enable flash test mode."]
pub type AttestW<'a, REG> = crate::BitWriter<'a, REG, Attest>;
impl<'a, REG> AttestW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Attest::En)
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Attest::Dis)
    }
}
#[doc = "ROM Read Protection Disable\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rdprrom {
    #[doc = "1: Disable"]
    Dis = 1,
    #[doc = "0: Enable"]
    En = 0,
}
impl From<Rdprrom> for bool {
    #[inline(always)]
    fn from(variant: Rdprrom) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RDPRROM` reader - ROM Read Protection Disable"]
pub type RdprromR = crate::BitReader<Rdprrom>;
impl RdprromR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rdprrom {
        match self.bits {
            true => Rdprrom::Dis,
            false => Rdprrom::En,
        }
    }
    #[doc = "Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rdprrom::Dis
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rdprrom::En
    }
}
#[doc = "Field `RDPRROM` writer - ROM Read Protection Disable"]
pub type RdprromW<'a, REG> = crate::BitWriter<'a, REG, Rdprrom>;
impl<'a, REG> RdprromW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rdprrom::Dis)
    }
    #[doc = "Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rdprrom::En)
    }
}
#[doc = "HSM Size. Valid Configuration for HSMSZ is 64KiB, 96KiB and 112KiB.\n\nValue on reset: 3"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Hsmsz {
    #[doc = "7: 112KB"]
    Size112 = 7,
    #[doc = "6: 96KB"]
    Size96 = 6,
    #[doc = "4: 64KB"]
    Size64 = 4,
}
impl From<Hsmsz> for u8 {
    #[inline(always)]
    fn from(variant: Hsmsz) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Hsmsz {
    type Ux = u8;
}
impl crate::IsEnum for Hsmsz {}
#[doc = "Field `HSMSZ` reader - HSM Size. Valid Configuration for HSMSZ is 64KiB, 96KiB and 112KiB."]
pub type HsmszR = crate::FieldReader<Hsmsz>;
impl HsmszR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Hsmsz> {
        match self.bits {
            7 => Some(Hsmsz::Size112),
            6 => Some(Hsmsz::Size96),
            4 => Some(Hsmsz::Size64),
            _ => None,
        }
    }
    #[doc = "112KB"]
    #[inline(always)]
    pub fn is_size_112(&self) -> bool {
        *self == Hsmsz::Size112
    }
    #[doc = "96KB"]
    #[inline(always)]
    pub fn is_size_96(&self) -> bool {
        *self == Hsmsz::Size96
    }
    #[doc = "64KB"]
    #[inline(always)]
    pub fn is_size_64(&self) -> bool {
        *self == Hsmsz::Size64
    }
}
#[doc = "Field `HSMSZ` writer - HSM Size. Valid Configuration for HSMSZ is 64KiB, 96KiB and 112KiB."]
pub type HsmszW<'a, REG> = crate::FieldWriter<'a, REG, 3, Hsmsz>;
impl<'a, REG> HsmszW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "112KB"]
    #[inline(always)]
    pub fn size_112(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size112)
    }
    #[doc = "96KB"]
    #[inline(always)]
    pub fn size_96(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size96)
    }
    #[doc = "64KB"]
    #[inline(always)]
    pub fn size_64(self) -> &'a mut crate::W<REG> {
        self.variant(Hsmsz::Size64)
    }
}
impl R {
    #[doc = "Bit 0 - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 B2TRMC1 B2TRMC0 B3TRMC1 B3TRMC0 FLBLCK CFG"]
    #[inline(always)]
    pub fn lock(&self) -> LockR {
        LockR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
    #[inline(always)]
    pub fn trmvlid(&self) -> TrmvlidR {
        TrmvlidR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit is used to enable flash test mode."]
    #[inline(always)]
    pub fn attest(&self) -> AttestR {
        AttestR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - ROM Read Protection Disable"]
    #[inline(always)]
    pub fn rdprrom(&self) -> RdprromR {
        RdprromR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 8:10 - HSM Size. Valid Configuration for HSMSZ is 64KiB, 96KiB and 112KiB."]
    #[inline(always)]
    pub fn hsmsz(&self) -> HsmszR {
        HsmszR::new(((self.bits >> 8) & 7) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Lock. Lock VIMS configuration. This bit is sticky '0' and when 0 write protects following registers FLWS1T FLWS2T PTRMC0 B0TRMC1 B0TRMC0 B1TRMC1 B1TRMC0 B2TRMC1 B2TRMC0 B3TRMC1 B3TRMC0 FLBLCK CFG"]
    #[inline(always)]
    pub fn lock(&mut self) -> LockW<'_, CfgSpec> {
        LockW::new(self, 0)
    }
    #[doc = "Bit 1 - TRIM Valid. This bit indicates if flash charge pump and bank trim values are as applicable."]
    #[inline(always)]
    pub fn trmvlid(&mut self) -> TrmvlidW<'_, CfgSpec> {
        TrmvlidW::new(self, 1)
    }
    #[doc = "Bit 2 - This bit is used to enable flash test mode."]
    #[inline(always)]
    pub fn attest(&mut self) -> AttestW<'_, CfgSpec> {
        AttestW::new(self, 2)
    }
    #[doc = "Bit 3 - ROM Read Protection Disable"]
    #[inline(always)]
    pub fn rdprrom(&mut self) -> RdprromW<'_, CfgSpec> {
        RdprromW::new(self, 3)
    }
    #[doc = "Bits 8:10 - HSM Size. Valid Configuration for HSMSZ is 64KiB, 96KiB and 112KiB."]
    #[inline(always)]
    pub fn hsmsz(&mut self) -> HsmszW<'_, CfgSpec> {
        HsmszW::new(self, 8)
    }
}
#[doc = "Configuration Register. This register is used for VIMS configuration. This register is writable only when CFG.LOCK is 1\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfgSpec;
impl crate::RegisterSpec for CfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfg::R`](R) reader structure"]
impl crate::Readable for CfgSpec {}
#[doc = "`write(|w| ..)` method takes [`cfg::W`](W) writer structure"]
impl crate::Writable for CfgSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CFG to value 0x0309"]
impl crate::Resettable for CfgSpec {
    const RESET_VALUE: u32 = 0x0309;
}
