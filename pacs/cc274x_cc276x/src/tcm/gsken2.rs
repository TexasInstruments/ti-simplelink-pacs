#[doc = "Register `GSKEN2` reader"]
pub type R = crate::R<Gsken2Spec>;
#[doc = "Register `GSKEN2` writer"]
pub type W = crate::W<Gsken2Spec>;
#[doc = "Field `EN` reader - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = Flash BANK 3 Trim read gasket enable \\[1\\] = Flash BANK 3 Non main region 0 read gasket enable \\[2\\] = Flash BANK 3 Non main region 1 read gasket enable"]
pub type EnR = crate::FieldReader;
#[doc = "Field `EN` writer - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = Flash BANK 3 Trim read gasket enable \\[1\\] = Flash BANK 3 Non main region 0 read gasket enable \\[2\\] = Flash BANK 3 Non main region 1 read gasket enable"]
pub type EnW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `PAR` reader - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN2\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN2\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN2\\[23:16\\])"]
pub type ParR = crate::BitReader;
#[doc = "Field `PAR` writer - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN2\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN2\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN2\\[23:16\\])"]
pub type ParW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:2 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = Flash BANK 3 Trim read gasket enable \\[1\\] = Flash BANK 3 Non main region 0 read gasket enable \\[2\\] = Flash BANK 3 Non main region 1 read gasket enable"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 29 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN2\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN2\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN2\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:2 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = Flash BANK 3 Trim read gasket enable \\[1\\] = Flash BANK 3 Non main region 0 read gasket enable \\[2\\] = Flash BANK 3 Non main region 1 read gasket enable"]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, Gsken2Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bit 29 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN2\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN2\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN2\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&mut self) -> ParW<'_, Gsken2Spec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::Reg::read) this register and get [`gsken2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gsken2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gsken2Spec;
impl crate::RegisterSpec for Gsken2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gsken2::R`](R) reader structure"]
impl crate::Readable for Gsken2Spec {}
#[doc = "`write(|w| ..)` method takes [`gsken2::W`](W) writer structure"]
impl crate::Writable for Gsken2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GSKEN2 to value 0x07"]
impl crate::Resettable for Gsken2Spec {
    const RESET_VALUE: u32 = 0x07;
}
