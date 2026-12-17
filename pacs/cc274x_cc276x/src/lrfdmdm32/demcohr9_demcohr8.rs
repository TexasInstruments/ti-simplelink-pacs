#[doc = "Register `DEMCOHR9_DEMCOHR8` reader"]
pub type R = crate::R<Demcohr9Demcohr8Spec>;
#[doc = "Field `DEMCOHR8_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demcohr8ValR = crate::FieldReader;
#[doc = "Field `DEMCOHR9_VAL` reader - Internal. Only to be used through TI provided API."]
pub type Demcohr9ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcohr8_val(&self) -> Demcohr8ValR {
        Demcohr8ValR::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 16:28 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn demcohr9_val(&self) -> Demcohr9ValR {
        Demcohr9ValR::new(((self.bits >> 16) & 0x1fff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::Reg::read) this register and get [`demcohr9_demcohr8::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Demcohr9Demcohr8Spec;
impl crate::RegisterSpec for Demcohr9Demcohr8Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`demcohr9_demcohr8::R`](R) reader structure"]
impl crate::Readable for Demcohr9Demcohr8Spec {}
#[doc = "`reset()` method sets DEMCOHR9_DEMCOHR8 to value 0"]
impl crate::Resettable for Demcohr9Demcohr8Spec {}
