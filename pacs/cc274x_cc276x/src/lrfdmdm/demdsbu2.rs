#[doc = "Register `DEMDSBU2` reader"]
pub type R = crate::R<Demdsbu2Spec>;
#[doc = "Register `DEMDSBU2` writer"]
pub type W = crate::W<Demdsbu2Spec>;
#[doc = "Field `DSBUAVGLENGTH` reader - Internal. Only to be used through TI provided API."]
pub type DsbuavglengthR = crate::FieldReader<u16>;
#[doc = "Field `DSBUAVGLENGTH` writer - Internal. Only to be used through TI provided API."]
pub type DsbuavglengthW<'a, REG> = crate::FieldWriter<'a, REG, 9, u16>;
impl R {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbuavglength(&self) -> DsbuavglengthR {
        DsbuavglengthR::new((self.bits & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:8 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dsbuavglength(&mut self) -> DsbuavglengthW<'_, Demdsbu2Spec> {
        DsbuavglengthW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demdsbu2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demdsbu2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demdsbu2Spec;
impl crate::RegisterSpec for Demdsbu2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demdsbu2::R`](R) reader structure"]
impl crate::Readable for Demdsbu2Spec {}
#[doc = "`write(|w| ..)` method takes [`demdsbu2::W`](W) writer structure"]
impl crate::Writable for Demdsbu2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMDSBU2 to value 0"]
impl crate::Resettable for Demdsbu2Spec {}
