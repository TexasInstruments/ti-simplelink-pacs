#[doc = "Register `DEMPHAC7` reader"]
pub type R = crate::R<Demphac7Spec>;
#[doc = "Register `DEMPHAC7` writer"]
pub type W = crate::W<Demphac7Spec>;
#[doc = "Field `TR6348` reader - Internal. Only to be used through TI provided API."]
pub type Tr6348R = crate::FieldReader<u16>;
#[doc = "Field `TR6348` writer - Internal. Only to be used through TI provided API."]
pub type Tr6348W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr6348(&self) -> Tr6348R {
        Tr6348R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn tr6348(&mut self) -> Tr6348W<'_, Demphac7Spec> {
        Tr6348W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac7::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demphac7::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac7Spec;
impl crate::RegisterSpec for Demphac7Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac7::R`](R) reader structure"]
impl crate::Readable for Demphac7Spec {}
#[doc = "`write(|w| ..)` method takes [`demphac7::W`](W) writer structure"]
impl crate::Writable for Demphac7Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMPHAC7 to value 0"]
impl crate::Resettable for Demphac7Spec {}
