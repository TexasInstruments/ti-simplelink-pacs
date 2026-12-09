#[doc = "Register `DEMPHAC3_DEMPHAC2` reader"]
pub type R = crate::R<Demphac3Demphac2Spec>;
#[doc = "Register `DEMPHAC3_DEMPHAC2` writer"]
pub type W = crate::W<Demphac3Demphac2Spec>;
#[doc = "Field `BETA` reader - Internal. Only to be used through TI provided API."]
pub type BetaR = crate::FieldReader;
#[doc = "Field `BETA` writer - Internal. Only to be used through TI provided API."]
pub type BetaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `ALPHA` reader - Internal. Only to be used through TI provided API."]
pub type AlphaR = crate::FieldReader;
#[doc = "Field `ALPHA` writer - Internal. Only to be used through TI provided API."]
pub type AlphaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `IIRBW` reader - Internal. Only to be used through TI provided API."]
pub type IirbwR = crate::FieldReader;
#[doc = "Field `IIRBW` writer - Internal. Only to be used through TI provided API."]
pub type IirbwW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&self) -> BetaR {
        BetaR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&self) -> AlphaR {
        AlphaR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&self) -> IirbwR {
        IirbwR::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&mut self) -> BetaW<'_, Demphac3Demphac2Spec> {
        BetaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&mut self) -> AlphaW<'_, Demphac3Demphac2Spec> {
        AlphaW::new(self, 8)
    }
    #[doc = "Bits 16:17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&mut self) -> IirbwW<'_, Demphac3Demphac2Spec> {
        IirbwW::new(self, 16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac3_demphac2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac3_demphac2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac3Demphac2Spec;
impl crate::RegisterSpec for Demphac3Demphac2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac3_demphac2::R`](R) reader structure"]
impl crate::Readable for Demphac3Demphac2Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac3_demphac2::W`](W) writer structure"]
impl crate::Writable for Demphac3Demphac2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC3_DEMPHAC2 to value 0"]
impl crate::Resettable for Demphac3Demphac2Spec {}
