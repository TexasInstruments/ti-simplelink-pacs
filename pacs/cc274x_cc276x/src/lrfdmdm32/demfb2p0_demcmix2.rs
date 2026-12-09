#[doc = "Register `DEMFB2P0_DEMCMIX2` reader"]
pub type R = crate::R<Demfb2p0Demcmix2Spec>;
#[doc = "Register `DEMFB2P0_DEMCMIX2` writer"]
pub type W = crate::W<Demfb2p0Demcmix2Spec>;
#[doc = "Field `N` reader - Internal. Only to be used through TI provided API."]
pub type NR = crate::FieldReader<u16>;
#[doc = "Field `N` writer - Internal. Only to be used through TI provided API."]
pub type NW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
#[doc = "Field `ALPHA` reader - Internal. Only to be used through TI provided API."]
pub type AlphaR = crate::FieldReader;
#[doc = "Field `ALPHA` writer - Internal. Only to be used through TI provided API."]
pub type AlphaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
#[doc = "Field `BETA` reader - Internal. Only to be used through TI provided API."]
pub type BetaR = crate::FieldReader;
#[doc = "Field `BETA` writer - Internal. Only to be used through TI provided API."]
pub type BetaW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn n(&self) -> NR {
        NR::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&self) -> AlphaR {
        AlphaR::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&self) -> BetaR {
        BetaR::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn n(&mut self) -> NW<'_, Demfb2p0Demcmix2Spec> {
        NW::new(self, 0)
    }
    #[doc = "Bits 16:23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn alpha(&mut self) -> AlphaW<'_, Demfb2p0Demcmix2Spec> {
        AlphaW::new(self, 16)
    }
    #[doc = "Bits 24:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn beta(&mut self) -> BetaW<'_, Demfb2p0Demcmix2Spec> {
        BetaW::new(self, 24)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demfb2p0_demcmix2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demfb2p0_demcmix2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demfb2p0Demcmix2Spec;
impl crate::RegisterSpec for Demfb2p0Demcmix2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demfb2p0_demcmix2::R`](R) reader structure"]
impl crate::Readable for Demfb2p0Demcmix2Spec {}
#[doc = "`write(|w| ..)` method takes [`demfb2p0_demcmix2::W`](W) writer structure"]
impl crate::Writable for Demfb2p0Demcmix2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMFB2P0_DEMCMIX2 to value 0"]
impl crate::Resettable for Demfb2p0Demcmix2Spec {}
