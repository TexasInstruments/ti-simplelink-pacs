#[doc = "Register `DEMFB2P0` reader"]
pub type R = crate::R<Demfb2p0Spec>;
#[doc = "Register `DEMFB2P0` writer"]
pub type W = crate::W<Demfb2p0Spec>;
#[doc = "Field `ALPHA` reader - Internal. Only to be used through TI provided API."]
pub type AlphaR = crate::FieldReader;
#[doc = "Field `ALPHA` writer - Internal. Only to be used through TI provided API."]
pub type AlphaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `BETA` reader - Internal. Only to be used through TI provided API."]
pub type BetaR = crate::FieldReader;
#[doc = "Field `BETA` writer - Internal. Only to be used through TI provided API."]
pub type BetaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&self) -> AlphaR {
        AlphaR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&self) -> BetaR {
        BetaR::new(((self.bits >> 8) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&mut self) -> AlphaW<'_, Demfb2p0Spec> {
        AlphaW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&mut self) -> BetaW<'_, Demfb2p0Spec> {
        BetaW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p0Spec;
impl crate::RegisterSpec for Demfb2p0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p0::R`](R) reader structure"]
impl crate::Readable for Demfb2p0Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p0::W`](W) writer structure"]
impl crate::Writable for Demfb2p0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P0 to value 0"]
impl crate::Resettable for Demfb2p0Spec {}
