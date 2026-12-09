#[doc = "Register `DEMPHAC8` reader"]
pub type R = crate::R<Demphac8Spec>;
#[doc = "Field `METRIC00` reader - Internal. Only to be used through TI provided API."]
pub type Metric00R = crate::FieldReader;
#[doc = "Field `METRIC01` reader - Internal. Only to be used through TI provided API."]
pub type Metric01R = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric00(&self) -> Metric00R {
        Metric00R::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn metric01(&self) -> Metric01R {
        Metric01R::new(((self.bits >> 8) & 0xff) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demphac8::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demphac8Spec;
impl crate::RegisterSpec for Demphac8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demphac8::R`](R) reader structure"]
impl crate::Readable for Demphac8Spec {}
#[doc = "`reset()` method sets DEMPHAC8 to value 0"]
impl crate::Resettable for Demphac8Spec {}
