#[doc = "Register `DEMCOHR5_DEMCOHR4` reader"]
pub type R = crate::R<Demcohr5Demcohr4Spec>;
#[doc = "Register `DEMCOHR5_DEMCOHR4` writer"]
pub type W = crate::W<Demcohr5Demcohr4Spec>;
#[doc = "Field `REF3116` reader - Internal. Only to be used through TI provided API."]
pub type Ref3116R = crate::FieldReader<u16>;
#[doc = "Field `REF3116` writer - Internal. Only to be used through TI provided API."]
pub type Ref3116W<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref3116(&self) -> Ref3116R {
        Ref3116R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ref3116(&mut self) -> Ref3116W<'_, Demcohr5Demcohr4Spec> {
        Ref3116W::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr5_demcohr4::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`demcohr5_demcohr4::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr5Demcohr4Spec;
impl crate::RegisterSpec for Demcohr5Demcohr4Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr5_demcohr4::R`](R) reader structure"]
impl crate::Readable for Demcohr5Demcohr4Spec {}
#[doc = "`write(|w| ..)` method takes [`demcohr5_demcohr4::W`](W) writer structure"]
impl crate::Writable for Demcohr5Demcohr4Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DEMCOHR5_DEMCOHR4 to value 0"]
impl crate::Resettable for Demcohr5Demcohr4Spec {}
