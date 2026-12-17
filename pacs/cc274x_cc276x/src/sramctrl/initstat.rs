#[doc = "Register `INITSTAT` reader"]
pub type R = crate::R<InitstatSpec>;
#[doc = "Field `BUSY` reader - Each bit indicate that corresponding bank is getting initialzed"]
pub type BusyR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:9 - Each bit indicate that corresponding bank is getting initialzed"]
    #[inline(always)]
    pub fn busy(&self) -> BusyR {
        BusyR::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "Initilizataion Status\n\nYou can [`read`](crate::Reg::read) this register and get [`initstat::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InitstatSpec;
impl crate::RegisterSpec for InitstatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`initstat::R`](R) reader structure"]
impl crate::Readable for InitstatSpec {}
#[doc = "`reset()` method sets INITSTAT to value 0"]
impl crate::Resettable for InitstatSpec {}
