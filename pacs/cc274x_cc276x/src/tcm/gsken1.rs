#[doc = "Register `GSKEN1` reader"]
pub type R = crate::R<Gsken1Spec>;
#[doc = "Register `GSKEN1` writer"]
pub type W = crate::W<Gsken1Spec>;
#[doc = "Field `EN` reader - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = ADC target gasket enable \\[1\\] = MICADC target gasket enable \\[2\\] = MICPGA target gasket enable \\[3\\] = CLKCTRL target gasket enable \\[4\\] = LGPT target gasket enable \\[5\\] = Flash target gasket enable \\[6\\] = VIMS target gasket enable \\[7\\] = HSM target gasket enable \\[8\\] = PMC target gasket enable \\[9\\] = CKMDIG target gasket enable \\[10\\] = RTC target gasket enable \\[11\\] = IOC target gasket enable \\[12\\] = SYS0 target gasket enable \\[13\\] = EVTULL target gasket enable \\[14\\] = PMUDIG target gasket enable \\[15\\] = DEBUGSS target gasket enable \\[16\\] = HSM mailbox 1 target gasket enable \\[17\\] = HSM mailbox 2 target gasket enable \\[18\\] = HSM mailbox 3 target gasket enable \\[19\\] = HSM mailbox 4 target gasket enable \\[20\\] = HSM config target gasket enable \\[21\\] = Flash BANK 2 Trim read gasket enable \\[22\\] = Flash BANK 2 Non main region 0 read gasket enable \\[23\\] = Flash BANK 2 Non main region 1 read gasket enable"]
pub type EnR = crate::FieldReader<u32>;
#[doc = "Field `EN` writer - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = ADC target gasket enable \\[1\\] = MICADC target gasket enable \\[2\\] = MICPGA target gasket enable \\[3\\] = CLKCTRL target gasket enable \\[4\\] = LGPT target gasket enable \\[5\\] = Flash target gasket enable \\[6\\] = VIMS target gasket enable \\[7\\] = HSM target gasket enable \\[8\\] = PMC target gasket enable \\[9\\] = CKMDIG target gasket enable \\[10\\] = RTC target gasket enable \\[11\\] = IOC target gasket enable \\[12\\] = SYS0 target gasket enable \\[13\\] = EVTULL target gasket enable \\[14\\] = PMUDIG target gasket enable \\[15\\] = DEBUGSS target gasket enable \\[16\\] = HSM mailbox 1 target gasket enable \\[17\\] = HSM mailbox 2 target gasket enable \\[18\\] = HSM mailbox 3 target gasket enable \\[19\\] = HSM mailbox 4 target gasket enable \\[20\\] = HSM config target gasket enable \\[21\\] = Flash BANK 2 Trim read gasket enable \\[22\\] = Flash BANK 2 Non main region 0 read gasket enable \\[23\\] = Flash BANK 2 Non main region 1 read gasket enable"]
pub type EnW<'a, REG> = crate::FieldWriter<'a, REG, 24, u32>;
#[doc = "Field `PAR` reader - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN1\\[23:16\\])"]
pub type ParR = crate::FieldReader;
#[doc = "Field `PAR` writer - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN1\\[23:16\\])"]
pub type ParW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
impl R {
    #[doc = "Bits 0:23 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = ADC target gasket enable \\[1\\] = MICADC target gasket enable \\[2\\] = MICPGA target gasket enable \\[3\\] = CLKCTRL target gasket enable \\[4\\] = LGPT target gasket enable \\[5\\] = Flash target gasket enable \\[6\\] = VIMS target gasket enable \\[7\\] = HSM target gasket enable \\[8\\] = PMC target gasket enable \\[9\\] = CKMDIG target gasket enable \\[10\\] = RTC target gasket enable \\[11\\] = IOC target gasket enable \\[12\\] = SYS0 target gasket enable \\[13\\] = EVTULL target gasket enable \\[14\\] = PMUDIG target gasket enable \\[15\\] = DEBUGSS target gasket enable \\[16\\] = HSM mailbox 1 target gasket enable \\[17\\] = HSM mailbox 2 target gasket enable \\[18\\] = HSM mailbox 3 target gasket enable \\[19\\] = HSM mailbox 4 target gasket enable \\[20\\] = HSM config target gasket enable \\[21\\] = Flash BANK 2 Trim read gasket enable \\[22\\] = Flash BANK 2 Non main region 0 read gasket enable \\[23\\] = Flash BANK 2 Non main region 1 read gasket enable"]
    #[inline(always)]
    pub fn en(&self) -> EnR {
        EnR::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN1\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&self) -> ParR {
        ParR::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Bits 0:23 - Gasket enable. The gasket bit to IP mapping is given as follows :- \\[0\\] = ADC target gasket enable \\[1\\] = MICADC target gasket enable \\[2\\] = MICPGA target gasket enable \\[3\\] = CLKCTRL target gasket enable \\[4\\] = LGPT target gasket enable \\[5\\] = Flash target gasket enable \\[6\\] = VIMS target gasket enable \\[7\\] = HSM target gasket enable \\[8\\] = PMC target gasket enable \\[9\\] = CKMDIG target gasket enable \\[10\\] = RTC target gasket enable \\[11\\] = IOC target gasket enable \\[12\\] = SYS0 target gasket enable \\[13\\] = EVTULL target gasket enable \\[14\\] = PMUDIG target gasket enable \\[15\\] = DEBUGSS target gasket enable \\[16\\] = HSM mailbox 1 target gasket enable \\[17\\] = HSM mailbox 2 target gasket enable \\[18\\] = HSM mailbox 3 target gasket enable \\[19\\] = HSM mailbox 4 target gasket enable \\[20\\] = HSM config target gasket enable \\[21\\] = Flash BANK 2 Trim read gasket enable \\[22\\] = Flash BANK 2 Non main region 0 read gasket enable \\[23\\] = Flash BANK 2 Non main region 1 read gasket enable"]
    #[inline(always)]
    pub fn en(&mut self) -> EnW<'_, Gsken1Spec> {
        EnW::new(self, 0)
    }
    #[doc = "Bits 29:31 - Parity bits. Bit 29 stores the odd parity for bits 0 to 7. Bit 30 stores the odd parity of bits 8 to 15. Bit 31 stores the odd parity of bits 23 to 16. PAR\\[29\\] = ~XOR(GSKEN1\\[7:0\\]) PAR\\[30\\] = ~XOR(GSKEN1\\[15:8\\]) PAR\\[31\\] = ~XOR(GSKEN1\\[23:16\\])"]
    #[inline(always)]
    pub fn par(&mut self) -> ParW<'_, Gsken1Spec> {
        ParW::new(self, 29)
    }
}
#[doc = "This register is used to store gasket configuration. This register is protected by odd parity bits.\n\nYou can [`read`](crate::Reg::read) this register and get [`gsken1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`gsken1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Gsken1Spec;
impl crate::RegisterSpec for Gsken1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`gsken1::R`](R) reader structure"]
impl crate::Readable for Gsken1Spec {}
#[doc = "`write(|w| ..)` method takes [`gsken1::W`](W) writer structure"]
impl crate::Writable for Gsken1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets GSKEN1 to value 0xe0ff_ffff"]
impl crate::Resettable for Gsken1Spec {
    const RESET_VALUE: u32 = 0xe0ff_ffff;
}
