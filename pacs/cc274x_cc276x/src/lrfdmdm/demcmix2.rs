#[doc = "Register `DEMCMIX2` reader"]
pub type R = crate::R<Demcmix2Spec>;
#[doc = "Register `DEMCMIX2` writer"]
pub type W = crate::W<Demcmix2Spec>;
#[doc = "Field `N` reader - Internal. Only to be used through TI provided API."]
pub type NR = crate::FieldReader<u16>;
#[doc = "Field `N` writer - Internal. Only to be used through TI provided API."]
pub type NW<'a, REG> = crate::FieldWriter<'a, REG, 13, u16>;
impl R {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn n(&self) -> NR {
        NR::new((self.bits & 0x1fff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:12 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn n(&mut self) -> NW<'_, Demcmix2Spec> {
        NW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcmix2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcmix2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcmix2Spec;
impl crate::RegisterSpec for Demcmix2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcmix2::R`](R) reader structure"]
impl crate::Readable for Demcmix2Spec {}
#[doc = "`write(|w| ..)` method takes [`demcmix2::W`](W) writer structure"]
impl crate::Writable for Demcmix2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCMIX2 to value 0"]
impl crate::Resettable for Demcmix2Spec {}
