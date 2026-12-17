#[doc = "Register `DEMCOHR2` reader"]
pub type R = crate::R<Demcohr2Spec>;
#[doc = "Register `DEMCOHR2` writer"]
pub type W = crate::W<Demcohr2Spec>;
#[doc = "Field `REFLEN` reader - Internal. Only to be used through TI provided API."]
pub type ReflenR = crate::FieldReader;
#[doc = "Field `REFLEN` writer - Internal. Only to be used through TI provided API."]
pub type ReflenW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
#[doc = "Field `REFROT` reader - Internal. Only to be used through TI provided API."]
pub type RefrotR = crate::FieldReader;
#[doc = "Field `REFROT` writer - Internal. Only to be used through TI provided API."]
pub type RefrotW<'a, REG> = crate::FieldWriter<'a, REG, 5>;
impl R {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reflen(&self) -> ReflenR {
        ReflenR::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refrot(&self) -> RefrotR {
        RefrotR::new(((self.bits >> 5) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn reflen(&mut self) -> ReflenW<'_, Demcohr2Spec> {
        ReflenW::new(self, 0)
    }
    #[doc = "Bits 5:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn refrot(&mut self) -> RefrotW<'_, Demcohr2Spec> {
        RefrotW::new(self, 5)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr2Spec;
impl crate::RegisterSpec for Demcohr2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr2::R`](R) reader structure"]
impl crate::Readable for Demcohr2Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr2::W`](W) writer structure"]
impl crate::Writable for Demcohr2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR2 to value 0"]
impl crate::Resettable for Demcohr2Spec {}
