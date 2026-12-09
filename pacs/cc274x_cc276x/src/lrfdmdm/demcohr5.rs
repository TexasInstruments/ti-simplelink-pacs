#[doc = "Register `DEMCOHR5` reader"]
pub type R = crate::R<Demcohr5Spec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0xffff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr5::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr5Spec;
impl crate::RegisterSpec for Demcohr5Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr5::R`](R) reader structure"]
impl crate::Readable for Demcohr5Spec {}
#[doc = "`reset()` method sets DEMCOHR5 to value 0"]
impl crate::Resettable for Demcohr5Spec {}
