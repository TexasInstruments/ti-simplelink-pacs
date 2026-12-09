#[doc = "Register `DEMPHAC4` reader"]
pub type R = crate::R<Demphac4Spec>;
#[doc = "Register `DEMPHAC4` writer"]
pub type W = crate::W<Demphac4Spec>;
#[doc = "Field `TR150` reader - Internal. Only to be used through TI provided API."]
pub type Tr150R = crate::FieldReader<u16>;
#[doc = "Field `TR150` writer - Internal. Only to be used through TI provided API."]
pub type Tr150W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr150(&self) -> Tr150R {
        Tr150R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr150(&mut self) -> Tr150W<'_, Demphac4Spec> {
        Tr150W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac4Spec;
impl crate::RegisterSpec for Demphac4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac4::R`](R) reader structure"]
impl crate::Readable for Demphac4Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac4::W`](W) writer structure"]
impl crate::Writable for Demphac4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC4 to value 0"]
impl crate::Resettable for Demphac4Spec {}
