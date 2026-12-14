#[doc = "Register `WEPRAUX` reader"]
pub type R = crate::R<WeprauxSpec>;
#[doc = "Register `WEPRAUX` writer"]
pub type W = crate::W<WeprauxSpec>;
#[doc = "Field `CCFG` reader - Write/Erase Protection for CCFG"]
pub type CcfgR = crate::BitReader;
#[doc = "Field `CCFG` writer - Write/Erase Protection for CCFG"]
pub type CcfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FCFG` reader - Write/Erase Protection for FCFG"]
pub type FcfgR = crate::BitReader;
#[doc = "Field `FCFG` writer - Write/Erase Protection for FCFG"]
pub type FcfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ENGR` reader - Write/Erase Protection for ENGR"]
pub type EngrR = crate::BitReader;
#[doc = "Field `ENGR` writer - Write/Erase Protection for ENGR"]
pub type EngrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SCFG` reader - Write/Erase Protection for SCFG"]
pub type ScfgR = crate::BitReader;
#[doc = "Field `SCFG` writer - Write/Erase Protection for SCFG"]
pub type ScfgW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `VLOG` reader - Write/Erase Protection for VLOG"]
pub type VlogR = crate::BitReader;
#[doc = "Field `VLOG` writer - Write/Erase Protection for VLOG"]
pub type VlogW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B2NM0` reader - Write/Erase Protection for B2NM0"]
pub type B2nm0R = crate::BitReader;
#[doc = "Field `B2NM0` writer - Write/Erase Protection for B2NM0"]
pub type B2nm0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B2NM1` reader - Write/Erase Protection for B2NM1"]
pub type B2nm1R = crate::BitReader;
#[doc = "Field `B2NM1` writer - Write/Erase Protection for B2NM1"]
pub type B2nm1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B2TRIM` reader - Write/Erase Protection for B2TRIM"]
pub type B2trimR = crate::BitReader;
#[doc = "Field `B2TRIM` writer - Write/Erase Protection for B2TRIM"]
pub type B2trimW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B3NM0` reader - Write/Erase Protection for B3NM0"]
pub type B3nm0R = crate::BitReader;
#[doc = "Field `B3NM0` writer - Write/Erase Protection for B3NM0"]
pub type B3nm0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B3NM1` reader - Write/Erase Protection for B3NM1"]
pub type B3nm1R = crate::BitReader;
#[doc = "Field `B3NM1` writer - Write/Erase Protection for B3NM1"]
pub type B3nm1W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `B3TRIM` reader - Write/Erase Protection for B3TRIM"]
pub type B3trimR = crate::BitReader;
#[doc = "Field `B3TRIM` writer - Write/Erase Protection for B3TRIM"]
pub type B3trimW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Write/Erase Protection for CCFG"]
    #[inline(always)]
    pub fn ccfg(&self) -> CcfgR {
        CcfgR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write/Erase Protection for FCFG"]
    #[inline(always)]
    pub fn fcfg(&self) -> FcfgR {
        FcfgR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write/Erase Protection for ENGR"]
    #[inline(always)]
    pub fn engr(&self) -> EngrR {
        EngrR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write/Erase Protection for SCFG"]
    #[inline(always)]
    pub fn scfg(&self) -> ScfgR {
        ScfgR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Write/Erase Protection for VLOG"]
    #[inline(always)]
    pub fn vlog(&self) -> VlogR {
        VlogR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Write/Erase Protection for B2NM0"]
    #[inline(always)]
    pub fn b2nm0(&self) -> B2nm0R {
        B2nm0R::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Write/Erase Protection for B2NM1"]
    #[inline(always)]
    pub fn b2nm1(&self) -> B2nm1R {
        B2nm1R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Write/Erase Protection for B2TRIM"]
    #[inline(always)]
    pub fn b2trim(&self) -> B2trimR {
        B2trimR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Write/Erase Protection for B3NM0"]
    #[inline(always)]
    pub fn b3nm0(&self) -> B3nm0R {
        B3nm0R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Write/Erase Protection for B3NM1"]
    #[inline(always)]
    pub fn b3nm1(&self) -> B3nm1R {
        B3nm1R::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Write/Erase Protection for B3TRIM"]
    #[inline(always)]
    pub fn b3trim(&self) -> B3trimR {
        B3trimR::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Write/Erase Protection for CCFG"]
    #[inline(always)]
    pub fn ccfg(&mut self) -> CcfgW<'_, WeprauxSpec> {
        CcfgW::new(self, 0)
    }
    #[doc = "Bit 1 - Write/Erase Protection for FCFG"]
    #[inline(always)]
    pub fn fcfg(&mut self) -> FcfgW<'_, WeprauxSpec> {
        FcfgW::new(self, 1)
    }
    #[doc = "Bit 2 - Write/Erase Protection for ENGR"]
    #[inline(always)]
    pub fn engr(&mut self) -> EngrW<'_, WeprauxSpec> {
        EngrW::new(self, 2)
    }
    #[doc = "Bit 3 - Write/Erase Protection for SCFG"]
    #[inline(always)]
    pub fn scfg(&mut self) -> ScfgW<'_, WeprauxSpec> {
        ScfgW::new(self, 3)
    }
    #[doc = "Bit 4 - Write/Erase Protection for VLOG"]
    #[inline(always)]
    pub fn vlog(&mut self) -> VlogW<'_, WeprauxSpec> {
        VlogW::new(self, 4)
    }
    #[doc = "Bit 5 - Write/Erase Protection for B2NM0"]
    #[inline(always)]
    pub fn b2nm0(&mut self) -> B2nm0W<'_, WeprauxSpec> {
        B2nm0W::new(self, 5)
    }
    #[doc = "Bit 6 - Write/Erase Protection for B2NM1"]
    #[inline(always)]
    pub fn b2nm1(&mut self) -> B2nm1W<'_, WeprauxSpec> {
        B2nm1W::new(self, 6)
    }
    #[doc = "Bit 7 - Write/Erase Protection for B2TRIM"]
    #[inline(always)]
    pub fn b2trim(&mut self) -> B2trimW<'_, WeprauxSpec> {
        B2trimW::new(self, 7)
    }
    #[doc = "Bit 8 - Write/Erase Protection for B3NM0"]
    #[inline(always)]
    pub fn b3nm0(&mut self) -> B3nm0W<'_, WeprauxSpec> {
        B3nm0W::new(self, 8)
    }
    #[doc = "Bit 9 - Write/Erase Protection for B3NM1"]
    #[inline(always)]
    pub fn b3nm1(&mut self) -> B3nm1W<'_, WeprauxSpec> {
        B3nm1W::new(self, 9)
    }
    #[doc = "Bit 10 - Write/Erase Protection for B3TRIM"]
    #[inline(always)]
    pub fn b3trim(&mut self) -> B3trimW<'_, WeprauxSpec> {
        B3trimW::new(self, 10)
    }
}
#[doc = "Write Erase Protect Auxillary. Flash Write/Erase protection for Non-Main, TRIM and ENGR Regions. This register is sticky 0\n\nYou can [`read`](crate::Reg::read) this register and get [`wepraux::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`wepraux::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct WeprauxSpec;
impl crate::RegisterSpec for WeprauxSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`wepraux::R`](R) reader structure"]
impl crate::Readable for WeprauxSpec {}
#[doc = "`write(|w| ..)` method takes [`wepraux::W`](W) writer structure"]
impl crate::Writable for WeprauxSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets WEPRAUX to value 0x07ff"]
impl crate::Resettable for WeprauxSpec {
    const RESET_VALUE: u32 = 0x07ff;
}
