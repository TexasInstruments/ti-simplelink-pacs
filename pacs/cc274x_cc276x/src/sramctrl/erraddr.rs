#[doc = "Register `ERRADDR` reader"]
pub type R = crate::R<ErraddrSpec>;
#[doc = "Field `ADDR` reader - Error Address Offset.##br##This holds the address offset that first generated the parity error and an interrupt is generatled. ##br##This register is 'Clear-On-Read'"]
pub type AddrR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Error Address Offset.##br##This holds the address offset that first generated the parity error and an interrupt is generatled. ##br##This register is 'Clear-On-Read'"]
    #[inline(always)]
    pub fn addr(&self) -> AddrR {
        AddrR::new(self.bits)
    }
}
#[doc = "Error Address\n\nYou can [`read`](crate::Reg::read) this register and get [`erraddr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct ErraddrSpec;
impl crate::RegisterSpec for ErraddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`erraddr::R`](R) reader structure"]
impl crate::Readable for ErraddrSpec {}
#[doc = "`reset()` method sets ERRADDR to value 0"]
impl crate::Resettable for ErraddrSpec {}
