#[doc = "Register `DEMPHAC3` reader"]
pub type R = crate::R<Demphac3Spec>;
#[doc = "Register `DEMPHAC3` writer"]
pub type W = crate::W<Demphac3Spec>;
#[doc = "Field `IIRBW` reader - Internal. Only to be used through TI provided API."]
pub type IirbwR = crate::FieldReader;
#[doc = "Field `IIRBW` writer - Internal. Only to be used through TI provided API."]
pub type IirbwW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
impl R {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&self) -> IirbwR {
        IirbwR::new((self.bits & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn iirbw(&mut self) -> IirbwW<'_, Demphac3Spec> {
        IirbwW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac3Spec;
impl crate::RegisterSpec for Demphac3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac3::R`](R) reader structure"]
impl crate::Readable for Demphac3Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac3::W`](W) writer structure"]
impl crate::Writable for Demphac3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC3 to value 0"]
impl crate::Resettable for Demphac3Spec {}
