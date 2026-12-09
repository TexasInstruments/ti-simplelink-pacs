#[doc = "Register `CFG` reader"]
pub type R = crate::R<CfgSpec>;
#[doc = "Register `CFG` writer"]
pub type W = crate::W<CfgSpec>;
#[doc = "Error Checking Enable\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ecen {
    #[doc = "3: Enable ECC"]
    Eccen = 3,
    #[doc = "1: Enable Parity"]
    Paren = 1,
    #[doc = "0: No Error Checking"]
    Dis = 0,
}
impl From<Ecen> for u8 {
    #[inline(always)]
    fn from(variant: Ecen) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ecen {
    type Ux = u8;
}
impl crate::IsEnum for Ecen {}
#[doc = "Field `ECEN` reader - Error Checking Enable"]
pub type EcenR = crate::FieldReader<Ecen>;
impl EcenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ecen> {
        match self.bits {
            3 => Some(Ecen::Eccen),
            1 => Some(Ecen::Paren),
            0 => Some(Ecen::Dis),
            _ => None,
        }
    }
    #[doc = "Enable ECC"]
    #[inline(always)]
    pub fn is_eccen(&self) -> bool {
        *self == Ecen::Eccen
    }
    #[doc = "Enable Parity"]
    #[inline(always)]
    pub fn is_paren(&self) -> bool {
        *self == Ecen::Paren
    }
    #[doc = "No Error Checking"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ecen::Dis
    }
}
#[doc = "Field `ECEN` writer - Error Checking Enable"]
pub type EcenW<'a, REG> = crate::FieldWriter<'a, REG, 2, Ecen>;
impl<'a, REG> EcenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Enable ECC"]
    #[inline(always)]
    pub fn eccen(self) -> &'a mut crate::W<REG> {
        self.variant(Ecen::Eccen)
    }
    #[doc = "Enable Parity"]
    #[inline(always)]
    pub fn paren(self) -> &'a mut crate::W<REG> {
        self.variant(Ecen::Paren)
    }
    #[doc = "No Error Checking"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ecen::Dis)
    }
}
#[doc = "Parity Debug Enable.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pardbgen {
    #[doc = "1: Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    En = 1,
    #[doc = "0: Disable Parity Debug. Normal operation"]
    Dis = 0,
}
impl From<Pardbgen> for bool {
    #[inline(always)]
    fn from(variant: Pardbgen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PARDBGEN` reader - Parity Debug Enable."]
pub type PardbgenR = crate::BitReader<Pardbgen>;
impl PardbgenR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pardbgen {
        match self.bits {
            true => Pardbgen::En,
            false => Pardbgen::Dis,
        }
    }
    #[doc = "Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pardbgen::En
    }
    #[doc = "Disable Parity Debug. Normal operation"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pardbgen::Dis
    }
}
#[doc = "Field `PARDBGEN` writer - Parity Debug Enable."]
pub type PardbgenW<'a, REG> = crate::BitWriter<'a, REG, Pardbgen>;
impl<'a, REG> PardbgenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Enable Parity Debug. An address offset can be written to PARDBG.ADDR and parity errors will be generated on reads from within this offset"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pardbgen::En)
    }
    #[doc = "Disable Parity Debug. Normal operation"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pardbgen::Dis)
    }
}
#[doc = "ECC Single Bit Error Detection and correction Event\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eccsevt {
    #[doc = "1: Event Enable"]
    En = 1,
    #[doc = "0: Event Disable"]
    Dis = 0,
}
impl From<Eccsevt> for bool {
    #[inline(always)]
    fn from(variant: Eccsevt) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ECCSEVT` reader - ECC Single Bit Error Detection and correction Event"]
pub type EccsevtR = crate::BitReader<Eccsevt>;
impl EccsevtR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Eccsevt {
        match self.bits {
            true => Eccsevt::En,
            false => Eccsevt::Dis,
        }
    }
    #[doc = "Event Enable"]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Eccsevt::En
    }
    #[doc = "Event Disable"]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Eccsevt::Dis
    }
}
#[doc = "Field `ECCSEVT` writer - ECC Single Bit Error Detection and correction Event"]
pub type EccsevtW<'a, REG> = crate::BitWriter<'a, REG, Eccsevt>;
impl<'a, REG> EccsevtW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Event Enable"]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Eccsevt::En)
    }
    #[doc = "Event Disable"]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Eccsevt::Dis)
    }
}
impl R {
    #[doc = "Bits 0:1 - Error Checking Enable"]
    #[inline(always)]
    pub fn ecen(&self) -> EcenR {
        EcenR::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 8 - Parity Debug Enable."]
    #[inline(always)]
    pub fn pardbgen(&self) -> PardbgenR {
        PardbgenR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 16 - ECC Single Bit Error Detection and correction Event"]
    #[inline(always)]
    pub fn eccsevt(&self) -> EccsevtR {
        EccsevtR::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:1 - Error Checking Enable"]
    #[inline(always)]
    pub fn ecen(&mut self) -> EcenW<'_, CfgSpec> {
        EcenW::new(self, 0)
    }
    #[doc = "Bit 8 - Parity Debug Enable."]
    #[inline(always)]
    pub fn pardbgen(&mut self) -> PardbgenW<'_, CfgSpec> {
        PardbgenW::new(self, 8)
    }
    #[doc = "Bit 16 - ECC Single Bit Error Detection and correction Event"]
    #[inline(always)]
    pub fn eccsevt(&mut self) -> EccsevtW<'_, CfgSpec> {
        EccsevtW::new(self, 16)
    }
}
#[doc = "Configuration Register\n\nYou can [`read`](crate::Reg::read) this register and get [`cfg::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cfg::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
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
#[doc = "`reset()` method sets CFG to value 0"]
impl crate::Resettable for CfgSpec {}
