#[doc = "Register `DEMCOHR4` reader"]
pub type R = crate::R<Demcohr4Spec>;
#[doc = "Register `DEMCOHR4` writer"]
pub type W = crate::W<Demcohr4Spec>;
#[doc = "Field `REF3116` reader - Internal. Only to be used through TI provided API."]
pub type Ref3116R = crate::FieldReader<u16>;
#[doc = "Field `REF3116` writer - Internal. Only to be used through TI provided API."]
pub type Ref3116W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref3116(&self) -> Ref3116R {
        Ref3116R::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref3116(&mut self) -> Ref3116W<'_, Demcohr4Spec> {
        Ref3116W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr4Spec;
impl crate::RegisterSpec for Demcohr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr4::R`](R) reader structure"]
impl crate::Readable for Demcohr4Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr4::W`](W) writer structure"]
impl crate::Writable for Demcohr4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR4 to value 0"]
impl crate::Resettable for Demcohr4Spec {}
