#[doc = "Register `DEMCOHR7_DEMCOHR6` reader"]
pub type R = crate::R<Demcohr7Demcohr6Spec>;
#[doc = "Field `DEMCOHR6_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demcohr6ValR = crate::FieldReader;
#[doc = "Field `DEMCOHR7_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demcohr7ValR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcohr6_val(&self) -> Demcohr6ValR {
        Demcohr6ValR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcohr7_val(&self) -> Demcohr7ValR {
        Demcohr7ValR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr7_demcohr6::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr7Demcohr6Spec;
impl crate::RegisterSpec for Demcohr7Demcohr6Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr7_demcohr6::R`](R) reader structure"]
impl crate::Readable for Demcohr7Demcohr6Spec {}
#[doc = "`reset()` method sets DEMCOHR7_DEMCOHR6 to value 0"]
impl crate::Resettable for Demcohr7Demcohr6Spec {}
