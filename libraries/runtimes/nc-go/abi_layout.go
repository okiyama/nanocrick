// Code generated from libraries/conformance/layout/fields.txt; the expected offsets and sizes are the copybook values.

package nc

import "unsafe"

// Compile-time layout asserts: each line fails to compile unless the binding's offset or size equals the copybook value
// (an index out of range when larger, a uintptr constant overflow when smaller).
// @spec NC-LIB-ABI-010, NC-LIB-ABI-001, NC-LIB-ABI-002, NC-LIB-ABI-003, NC-LIB-ABI-004, NC-LIB-ABI-005
var (
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.SequenceID))-0]                                                   // NC-WIRE-RECORD WR-SEQUENCE-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.SequenceID))-8]                                                     // NC-WIRE-RECORD WR-SEQUENCE-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.TimestampNs))-8]                                                  // NC-WIRE-RECORD WR-TIMESTAMP-NS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.TimestampNs))-8]                                                    // NC-WIRE-RECORD WR-TIMESTAMP-NS size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.DomainID))-16]                                                    // NC-WIRE-RECORD WR-DOMAIN-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.DomainID))-4]                                                       // NC-WIRE-RECORD WR-DOMAIN-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.CategoryCode))-20]                                                // NC-WIRE-RECORD WR-CATEGORY-CODE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.CategoryCode))-2]                                                   // NC-WIRE-RECORD WR-CATEGORY-CODE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.StatusFlag))-22]                                                  // NC-WIRE-RECORD WR-STATUS-FLAG offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.StatusFlag))-1]                                                     // NC-WIRE-RECORD WR-STATUS-FLAG size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.LayoutID))-23]                                                    // NC-WIRE-RECORD WR-LAYOUT-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.LayoutID))-1]                                                       // NC-WIRE-RECORD WR-LAYOUT-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.PrimaryValue))-24]                                                // NC-WIRE-RECORD WR-PRIMARY-VALUE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.PrimaryValue))-8]                                                   // NC-WIRE-RECORD WR-PRIMARY-VALUE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.SecondaryValue))-32]                                              // NC-WIRE-RECORD WR-SECONDARY-VALUE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.SecondaryValue))-8]                                                 // NC-WIRE-RECORD WR-SECONDARY-VALUE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.PrimaryValue)+0)-24]                                              // NC-WIRE-RECORD WR-PRIMARY-A offset
	_ = [1]struct{}{}[(4)-4]                                                                                          // NC-WIRE-RECORD WR-PRIMARY-A size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.PrimaryValue)+4)-28]                                              // NC-WIRE-RECORD WR-PRIMARY-B offset
	_ = [1]struct{}{}[(4)-4]                                                                                          // NC-WIRE-RECORD WR-PRIMARY-B size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.SecondaryValue)+0)-32]                                            // NC-WIRE-RECORD WR-SECONDARY-C offset
	_ = [1]struct{}{}[(4)-4]                                                                                          // NC-WIRE-RECORD WR-SECONDARY-C size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.SecondaryValue)+4)-36]                                            // NC-WIRE-RECORD WR-SECONDARY-D offset
	_ = [1]struct{}{}[(4)-4]                                                                                          // NC-WIRE-RECORD WR-SECONDARY-D size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.RecordCRC32))-40]                                                 // NC-WIRE-RECORD WR-RECORD-CRC32 offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.RecordCRC32))-4]                                                    // NC-WIRE-RECORD WR-RECORD-CRC32 size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.RecordFlags))-44]                                                 // NC-WIRE-RECORD WR-RECORD-FLAGS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.RecordFlags))-1]                                                    // NC-WIRE-RECORD WR-RECORD-FLAGS size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.DLQOpIndex))-45]                                                  // NC-WIRE-RECORD WR-DLQ-OP-INDEX offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.DLQOpIndex))-1]                                                     // NC-WIRE-RECORD WR-DLQ-OP-INDEX size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.DLQReason))-46]                                                   // NC-WIRE-RECORD WR-DLQ-REASON offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.DLQReason))-2]                                                      // NC-WIRE-RECORD WR-DLQ-REASON size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.OpScratch))-48]                                                   // NC-WIRE-RECORD WR-OP-SCRATCH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.OpScratch))-16]                                                     // NC-WIRE-RECORD WR-OP-SCRATCH size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.OpScratch)+0)-48]                                                 // NC-WIRE-RECORD WR-OP-SCRATCH-BYTE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.OpScratch[0]))-1]                                                   // NC-WIRE-RECORD WR-OP-SCRATCH-BYTE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload))-64]                                                     // NC-WIRE-RECORD WR-PAYLOAD offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}.Payload))-64]                                                       // NC-WIRE-RECORD WR-PAYLOAD size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(FraudAuthPayload{}.MerchantID))-64]      // NC-WIRE-RECORD WRF-MERCHANT-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(FraudAuthPayload{}.MerchantID))-8]                                               // NC-WIRE-RECORD WRF-MERCHANT-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(FraudAuthPayload{}.TerminalID))-72]      // NC-WIRE-RECORD WRF-TERMINAL-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(FraudAuthPayload{}.TerminalID))-4]                                               // NC-WIRE-RECORD WRF-TERMINAL-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(FraudAuthPayload{}.CurrencyNumeric))-76] // NC-WIRE-RECORD WRF-CURRENCY-NUMERIC offset
	_ = [1]struct{}{}[(unsafe.Sizeof(FraudAuthPayload{}.CurrencyNumeric))-2]                                          // NC-WIRE-RECORD WRF-CURRENCY-NUMERIC size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(FraudAuthPayload{}.EntryMode))-78]       // NC-WIRE-RECORD WRF-ENTRY-MODE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(FraudAuthPayload{}.EntryMode))-1]                                                // NC-WIRE-RECORD WRF-ENTRY-MODE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(FraudAuthPayload{}.CardPresent))-79]     // NC-WIRE-RECORD WRF-CARD-PRESENT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(FraudAuthPayload{}.CardPresent))-1]                                              // NC-WIRE-RECORD WRF-CARD-PRESENT size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.OrderID))-64]          // NC-WIRE-RECORD WRL-ORDER-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.OrderID))-8]                                                   // NC-WIRE-RECORD WRL-ORDER-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.OrigOrderID))-72]      // NC-WIRE-RECORD WRL-ORIG-ORDER-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.OrigOrderID))-8]                                               // NC-WIRE-RECORD WRL-ORIG-ORDER-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.TraderID))-80]         // NC-WIRE-RECORD WRL-TRADER-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.TraderID))-4]                                                  // NC-WIRE-RECORD WRL-TRADER-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.Side))-84]             // NC-WIRE-RECORD WRL-SIDE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.Side))-1]                                                      // NC-WIRE-RECORD WRL-SIDE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.TimeInForce))-85]      // NC-WIRE-RECORD WRL-TIME-IN-FORCE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.TimeInForce))-1]                                               // NC-WIRE-RECORD WRL-TIME-IN-FORCE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.OrderType))-86]        // NC-WIRE-RECORD WRL-ORDER-TYPE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.OrderType))-1]                                                 // NC-WIRE-RECORD WRL-ORDER-TYPE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.ExecQty))-88]          // NC-WIRE-RECORD WRL-EXEC-QTY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.ExecQty))-8]                                                   // NC-WIRE-RECORD WRL-EXEC-QTY size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(LobOrderPayload{}.ExecPriceTicks))-96]   // NC-WIRE-RECORD WRL-EXEC-PRICE-TICKS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(LobOrderPayload{}.ExecPriceTicks))-8]                                            // NC-WIRE-RECORD WRL-EXEC-PRICE-TICKS size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.TargetTick))-64]     // NC-WIRE-RECORD WRE-TARGET-TICK offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.TargetTick))-8]                                              // NC-WIRE-RECORD WRE-TARGET-TICK size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.PlayerID))-72]       // NC-WIRE-RECORD WRE-PLAYER-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.PlayerID))-4]                                                // NC-WIRE-RECORD WRE-PLAYER-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.TargetEntity))-76]   // NC-WIRE-RECORD WRE-TARGET-ENTITY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.TargetEntity))-4]                                            // NC-WIRE-RECORD WRE-TARGET-ENTITY size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.Amount))-80]         // NC-WIRE-RECORD WRE-AMOUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.Amount))-4]                                                  // NC-WIRE-RECORD WRE-AMOUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.EntityType))-84]     // NC-WIRE-RECORD WRE-ENTITY-TYPE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.EntityType))-2]                                              // NC-WIRE-RECORD WRE-ENTITY-TYPE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.AnimState))-86]      // NC-WIRE-RECORD WRE-ANIM-STATE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.AnimState))-2]                                               // NC-WIRE-RECORD WRE-ANIM-STATE size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.PosZUm))-88]         // NC-WIRE-RECORD WRE-POS-Z-UM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.PosZUm))-4]                                                  // NC-WIRE-RECORD WRE-POS-Z-UM size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(EcsCommandPayload{}.VelZMmS))-92]        // NC-WIRE-RECORD WRE-VEL-Z-MM-S offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EcsCommandPayload{}.VelZMmS))-4]                                                 // NC-WIRE-RECORD WRE-VEL-Z-MM-S size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(ClearingPayload{}.AuthSequenceID))-64]   // NC-WIRE-RECORD WRC-AUTH-SEQUENCE-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(ClearingPayload{}.AuthSequenceID))-8]                                            // NC-WIRE-RECORD WRC-AUTH-SEQUENCE-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(ClearingPayload{}.WindowID))-72]         // NC-WIRE-RECORD WRC-WINDOW-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(ClearingPayload{}.WindowID))-4]                                                  // NC-WIRE-RECORD WRC-WINDOW-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(WireRecord{}.Payload)+unsafe.Offsetof(ClearingPayload{}.CurrencyNumeric))-76]  // NC-WIRE-RECORD WRC-CURRENCY-NUMERIC offset
	_ = [1]struct{}{}[(unsafe.Sizeof(ClearingPayload{}.CurrencyNumeric))-2]                                           // NC-WIRE-RECORD WRC-CURRENCY-NUMERIC size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.TotalSpendCents))-0]                                            // NC-STATE-SLOT SSA-TOTAL-SPEND-CENTS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.TotalSpendCents))-8]                                              // NC-STATE-SLOT SSA-TOTAL-SPEND-CENTS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.TxCount))-8]                                                    // NC-STATE-SLOT SSA-TX-COUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.TxCount))-8]                                                      // NC-STATE-SLOT SSA-TX-COUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.LastTimestampNs))-16]                                           // NC-STATE-SLOT SSA-LAST-TIMESTAMP-NS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.LastTimestampNs))-8]                                              // NC-STATE-SLOT SSA-LAST-TIMESTAMP-NS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.LastGeoHash))-24]                                               // NC-STATE-SLOT SSA-LAST-GEO-HASH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.LastGeoHash))-8]                                                  // NC-STATE-SLOT SSA-LAST-GEO-HASH size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.RiskFlags)+0)-32]                                               // NC-STATE-SLOT SSA-RISK-SPEND offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.RiskFlags[0]))-1]                                                 // NC-STATE-SLOT SSA-RISK-SPEND size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.RiskFlags)+1)-33]                                               // NC-STATE-SLOT SSA-RISK-VELOCITY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.RiskFlags[0]))-1]                                                 // NC-STATE-SLOT SSA-RISK-VELOCITY size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountState{}.RiskFlags)+2)-34]                                               // NC-STATE-SLOT SSA-RISK-GEO offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountState{}.RiskFlags[0]))-1]                                                 // NC-STATE-SLOT SSA-RISK-GEO size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.PosXUm))-0]                                                      // NC-STATE-SLOT SSE-POS-X-UM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.PosXUm))-4]                                                        // NC-STATE-SLOT SSE-POS-X-UM size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.PosYUm))-4]                                                      // NC-STATE-SLOT SSE-POS-Y-UM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.PosYUm))-4]                                                        // NC-STATE-SLOT SSE-POS-Y-UM size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.VelXMmS))-8]                                                     // NC-STATE-SLOT SSE-VEL-X-MM-S offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.VelXMmS))-4]                                                       // NC-STATE-SLOT SSE-VEL-X-MM-S size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.VelYMmS))-12]                                                    // NC-STATE-SLOT SSE-VEL-Y-MM-S offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.VelYMmS))-4]                                                       // NC-STATE-SLOT SSE-VEL-Y-MM-S size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.RotationMrad))-16]                                               // NC-STATE-SLOT SSE-ROTATION-MRAD offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.RotationMrad))-4]                                                  // NC-STATE-SLOT SSE-ROTATION-MRAD size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.Health))-20]                                                     // NC-STATE-SLOT SSE-HEALTH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.Health))-4]                                                        // NC-STATE-SLOT SSE-HEALTH size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.EntityType))-24]                                                 // NC-STATE-SLOT SSE-ENTITY-TYPE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.EntityType))-2]                                                    // NC-STATE-SLOT SSE-ENTITY-TYPE size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.AnimState))-26]                                                  // NC-STATE-SLOT SSE-ANIM-STATE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.AnimState))-2]                                                     // NC-STATE-SLOT SSE-ANIM-STATE size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.StateFlags))-28]                                                 // NC-STATE-SLOT SSE-STATE-FLAGS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.StateFlags))-4]                                                    // NC-STATE-SLOT SSE-STATE-FLAGS size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.OwnerPlayerID))-32]                                              // NC-STATE-SLOT SSE-OWNER-PLAYER-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.OwnerPlayerID))-4]                                                 // NC-STATE-SLOT SSE-OWNER-PLAYER-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.LastAbilityTick))-36]                                            // NC-STATE-SLOT SSE-LAST-ABILITY-TICK offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.LastAbilityTick))-4]                                               // NC-STATE-SLOT SSE-LAST-ABILITY-TICK size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.PosZUm))-40]                                                     // NC-STATE-SLOT SSE-POS-Z-UM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.PosZUm))-4]                                                        // NC-STATE-SLOT SSE-POS-Z-UM size
	_ = [1]struct{}{}[(unsafe.Offsetof(EntityState{}.VelZMmS))-44]                                                    // NC-STATE-SLOT SSE-VEL-Z-MM-S offset
	_ = [1]struct{}{}[(unsafe.Sizeof(EntityState{}.VelZMmS))-4]                                                       // NC-STATE-SLOT SSE-VEL-Z-MM-S size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.TotalSpendCents))-0]                                    // NC-STATE-SLOT SSAW-TOTAL-SPEND-CENTS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.TotalSpendCents))-8]                                      // NC-STATE-SLOT SSAW-TOTAL-SPEND-CENTS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.TxCount))-8]                                            // NC-STATE-SLOT SSAW-TX-COUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.TxCount))-8]                                              // NC-STATE-SLOT SSAW-TX-COUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.LastTimestampNs))-16]                                   // NC-STATE-SLOT SSAW-LAST-TIMESTAMP-NS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.LastTimestampNs))-8]                                      // NC-STATE-SLOT SSAW-LAST-TIMESTAMP-NS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.LastGeoHash))-24]                                       // NC-STATE-SLOT SSAW-LAST-GEO-HASH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.LastGeoHash))-8]                                          // NC-STATE-SLOT SSAW-LAST-GEO-HASH size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.RiskFlags)+0)-32]                                       // NC-STATE-SLOT SSAW-RISK-SPEND offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0]))-1]                                         // NC-STATE-SLOT SSAW-RISK-SPEND size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.RiskFlags)+1)-33]                                       // NC-STATE-SLOT SSAW-RISK-VELOCITY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0]))-1]                                         // NC-STATE-SLOT SSAW-RISK-VELOCITY size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.RiskFlags)+2)-34]                                       // NC-STATE-SLOT SSAW-RISK-GEO offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0]))-1]                                         // NC-STATE-SLOT SSAW-RISK-GEO size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.WindowHead))-35]                                        // NC-STATE-SLOT SSAW-WINDOW-HEAD offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.WindowHead))-2]                                           // NC-STATE-SLOT SSAW-WINDOW-HEAD size
	_ = [1]struct{}{}[(unsafe.Offsetof(AccountWindowedState{}.WindowBuckets))-40]                                     // NC-STATE-SLOT SSAW-WINDOW-BUCKETS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AccountWindowedState{}.WindowBuckets))-24]                                       // NC-STATE-SLOT SSAW-WINDOW-BUCKETS size
	_ = [1]struct{}{}[(unsafe.Offsetof(TubulinDimerState{}.DisorderSeed))-0]                                          // NC-STATE-SLOT SST-DISORDER-SEED offset
	_ = [1]struct{}{}[(unsafe.Sizeof(TubulinDimerState{}.DisorderSeed))-8]                                            // NC-STATE-SLOT SST-DISORDER-SEED size
	_ = [1]struct{}{}[(unsafe.Offsetof(TubulinDimerState{}.FrameIndex))-8]                                            // NC-STATE-SLOT SST-FRAME-INDEX offset
	_ = [1]struct{}{}[(unsafe.Sizeof(TubulinDimerState{}.FrameIndex))-4]                                              // NC-STATE-SLOT SST-FRAME-INDEX size
	_ = [1]struct{}{}[(unsafe.Offsetof(TubulinDimerState{}.SitePresent))-12]                                          // NC-STATE-SLOT SST-SITE-PRESENT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(TubulinDimerState{}.SitePresent))-8]                                             // NC-STATE-SLOT SST-SITE-PRESENT size
	_ = [1]struct{}{}[(unsafe.Offsetof(TubulinDimerState{}.DimerFlags))-20]                                           // NC-STATE-SLOT SST-DIMER-FLAGS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(TubulinDimerState{}.DimerFlags))-1]                                              // NC-STATE-SLOT SST-DIMER-FLAGS size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.Magic))-0]                                                   // NC-SAVEPOINT-HEADER SH-MAGIC offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.Magic))-8]                                                     // NC-SAVEPOINT-HEADER SH-MAGIC size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.LayoutVersion))-8]                                           // NC-SAVEPOINT-HEADER SH-LAYOUT-VERSION offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.LayoutVersion))-2]                                             // NC-SAVEPOINT-HEADER SH-LAYOUT-VERSION size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.HeaderSize))-10]                                             // NC-SAVEPOINT-HEADER SH-HEADER-SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.HeaderSize))-2]                                                // NC-SAVEPOINT-HEADER SH-HEADER-SIZE size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.SlotSize))-12]                                               // NC-SAVEPOINT-HEADER SH-SLOT-SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.SlotSize))-2]                                                  // NC-SAVEPOINT-HEADER SH-SLOT-SIZE size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.ProfileID))-14]                                              // NC-SAVEPOINT-HEADER SH-PROFILE-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.ProfileID))-2]                                                 // NC-SAVEPOINT-HEADER SH-PROFILE-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.ChunkSize))-16]                                              // NC-SAVEPOINT-HEADER SH-CHUNK-SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.ChunkSize))-4]                                                 // NC-SAVEPOINT-HEADER SH-CHUNK-SIZE size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.ChunkCount))-20]                                             // NC-SAVEPOINT-HEADER SH-CHUNK-COUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.ChunkCount))-4]                                                // NC-SAVEPOINT-HEADER SH-CHUNK-COUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.SlotCount))-24]                                              // NC-SAVEPOINT-HEADER SH-SLOT-COUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.SlotCount))-8]                                                 // NC-SAVEPOINT-HEADER SH-SLOT-COUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.EpochID))-32]                                                // NC-SAVEPOINT-HEADER SH-EPOCH-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.EpochID))-8]                                                   // NC-SAVEPOINT-HEADER SH-EPOCH-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.IngressRecordOffset))-40]                                    // NC-SAVEPOINT-HEADER SH-INGRESS-REC-OFFSET offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.IngressRecordOffset))-8]                                       // NC-SAVEPOINT-HEADER SH-INGRESS-REC-OFFSET size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.EgressRecordOffset))-48]                                     // NC-SAVEPOINT-HEADER SH-EGRESS-REC-OFFSET offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.EgressRecordOffset))-8]                                        // NC-SAVEPOINT-HEADER SH-EGRESS-REC-OFFSET size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.DLQRecordOffset))-56]                                        // NC-SAVEPOINT-HEADER SH-DLQ-REC-OFFSET offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.DLQRecordOffset))-8]                                           // NC-SAVEPOINT-HEADER SH-DLQ-REC-OFFSET size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.StateRoot))-64]                                              // NC-SAVEPOINT-HEADER SH-STATE-ROOT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.StateRoot))-32]                                                // NC-SAVEPOINT-HEADER SH-STATE-ROOT size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.BarrierTimestampNs))-96]                                     // NC-SAVEPOINT-HEADER SH-BARRIER-TS-NS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.BarrierTimestampNs))-8]                                        // NC-SAVEPOINT-HEADER SH-BARRIER-TS-NS size
	_ = [1]struct{}{}[(unsafe.Offsetof(SavepointHeader{}.HeaderCRC32))-124]                                           // NC-SAVEPOINT-HEADER SH-HEADER-CRC32 offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}.HeaderCRC32))-4]                                               // NC-SAVEPOINT-HEADER SH-HEADER-CRC32 size
	_ = [1]struct{}{}[(unsafe.Offsetof(MerkleLeaf{}.ChunkHash))-0]                                                    // NC-SAVEPOINT-MERKLE-LEAF SM-CHUNK-HASH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(MerkleLeaf{}.ChunkHash))-32]                                                     // NC-SAVEPOINT-MERKLE-LEAF SM-CHUNK-HASH size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.TickID))-0]                                                       // NC-AUDIO-EVENT AE-TICK-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.TickID))-8]                                                         // NC-AUDIO-EVENT AE-TICK-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.PosXMm))-8]                                                       // NC-AUDIO-EVENT AE-POS-X-MM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.PosXMm))-4]                                                         // NC-AUDIO-EVENT AE-POS-X-MM size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.PosYMm))-12]                                                      // NC-AUDIO-EVENT AE-POS-Y-MM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.PosYMm))-4]                                                         // NC-AUDIO-EVENT AE-POS-Y-MM size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.SoundPatchID))-16]                                                // NC-AUDIO-EVENT AE-SOUND-PATCH-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.SoundPatchID))-2]                                                   // NC-AUDIO-EVENT AE-SOUND-PATCH-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.PitchOffsetCents))-18]                                            // NC-AUDIO-EVENT AE-PITCH-CENTS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.PitchOffsetCents))-2]                                               // NC-AUDIO-EVENT AE-PITCH-CENTS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.GainMilliDb))-20]                                                 // NC-AUDIO-EVENT AE-GAIN-MILLI-DB offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.GainMilliDb))-2]                                                    // NC-AUDIO-EVENT AE-GAIN-MILLI-DB size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.Flags))-22]                                                       // NC-AUDIO-EVENT AE-FLAGS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.Flags))-2]                                                          // NC-AUDIO-EVENT AE-FLAGS size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.SourceEntityID))-24]                                              // NC-AUDIO-EVENT AE-SOURCE-ENTITY-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.SourceEntityID))-4]                                                 // NC-AUDIO-EVENT AE-SOURCE-ENTITY-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(AudioEvent{}.PosZMm))-28]                                                      // NC-AUDIO-EVENT AE-POS-Z-MM offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}.PosZMm))-4]                                                         // NC-AUDIO-EVENT AE-POS-Z-MM size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.Magic))-0]                                                        // NC-RING-HEADER RH-MAGIC offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.Magic))-8]                                                          // NC-RING-HEADER RH-MAGIC size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.LayoutVersion))-8]                                                // NC-RING-HEADER RH-LAYOUT-VERSION offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.LayoutVersion))-2]                                                  // NC-RING-HEADER RH-LAYOUT-VERSION size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.RecordSize))-10]                                                  // NC-RING-HEADER RH-RECORD-SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.RecordSize))-2]                                                     // NC-RING-HEADER RH-RECORD-SIZE size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.Capacity))-16]                                                    // NC-RING-HEADER RH-CAPACITY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.Capacity))-8]                                                       // NC-RING-HEADER RH-CAPACITY size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.ProducerCursor))-128]                                             // NC-RING-HEADER RH-PRODUCER-CURSOR offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.ProducerCursor))-8]                                                 // NC-RING-HEADER RH-PRODUCER-CURSOR size
	_ = [1]struct{}{}[(unsafe.Offsetof(RingHeader{}.ConsumerCursor))-256]                                             // NC-RING-HEADER RH-CONSUMER-CURSOR offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}.ConsumerCursor))-8]                                                 // NC-RING-HEADER RH-CONSUMER-CURSOR size
	_ = [1]struct{}{}[(unsafe.Offsetof(KeydirEntry{}.ExternalKey))-0]                                                 // NC-KEYDIR-ENTRY KD-EXTERNAL-KEY offset
	_ = [1]struct{}{}[(unsafe.Sizeof(KeydirEntry{}.ExternalKey))-8]                                                   // NC-KEYDIR-ENTRY KD-EXTERNAL-KEY size
	_ = [1]struct{}{}[(unsafe.Offsetof(KeydirEntry{}.SlotIndex))-8]                                                   // NC-KEYDIR-ENTRY KD-SLOT-INDEX offset
	_ = [1]struct{}{}[(unsafe.Sizeof(KeydirEntry{}.SlotIndex))-4]                                                     // NC-KEYDIR-ENTRY KD-SLOT-INDEX size
	_ = [1]struct{}{}[(unsafe.Offsetof(KeydirEntry{}.State))-12]                                                      // NC-KEYDIR-ENTRY KD-STATE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(KeydirEntry{}.State))-4]                                                         // NC-KEYDIR-ENTRY KD-STATE size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.ABIVersion))-0]                                                    // NC-OP-INFO OI-ABI-VERSION offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.ABIVersion))-4]                                                      // NC-OP-INFO OI-ABI-VERSION size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.LayoutID))-4]                                                      // NC-OP-INFO OI-LAYOUT-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.LayoutID))-1]                                                        // NC-OP-INFO OI-LAYOUT-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.ProfileID))-6]                                                     // NC-OP-INFO OI-PROFILE-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.ProfileID))-2]                                                       // NC-OP-INFO OI-PROFILE-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.OwnedSlotBytes))-8]                                                // NC-OP-INFO OI-OWNED-SLOT-BYTES offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.OwnedSlotBytes))-8]                                                  // NC-OP-INFO OI-OWNED-SLOT-BYTES size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.AlgebraFlags))-16]                                                 // NC-OP-INFO OI-ALGEBRA-FLAGS offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.AlgebraFlags))-4]                                                    // NC-OP-INFO OI-ALGEBRA-FLAGS size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.OwnedScratchBytes))-20]                                            // NC-OP-INFO OI-OWNED-SCRATCH offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.OwnedScratchBytes))-4]                                               // NC-OP-INFO OI-OWNED-SCRATCH size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpInfoRaw{}.Name))-24]                                                         // NC-OP-INFO OI-NAME offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}.Name))-32]                                                           // NC-OP-INFO OI-NAME size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpCtx{}.EpochID))-0]                                                           // NC-OP-CTX OC-EPOCH-ID offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpCtx{}.EpochID))-8]                                                             // NC-OP-CTX OC-EPOCH-ID size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpCtx{}.OpIndex))-8]                                                           // NC-OP-CTX OC-OP-INDEX offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpCtx{}.OpIndex))-4]                                                             // NC-OP-CTX OC-OP-INDEX size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpCtx{}.OpCount))-12]                                                          // NC-OP-CTX OC-OP-COUNT offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpCtx{}.OpCount))-4]                                                             // NC-OP-CTX OC-OP-COUNT size
	_ = [1]struct{}{}[(unsafe.Offsetof(OpCtx{}.ABIVersion))-16]                                                       // NC-OP-CTX OC-ABI-VERSION offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpCtx{}.ABIVersion))-4]                                                          // NC-OP-CTX OC-ABI-VERSION size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-WIRE-RECORD @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(WireRecord{}))-128]                                                              // NC-WIRE-RECORD @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-STATE-SLOT @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(StateSlot{}))-64]                                                                // NC-STATE-SLOT @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-SAVEPOINT-HEADER @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(SavepointHeader{}))-128]                                                         // NC-SAVEPOINT-HEADER @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-SAVEPOINT-MERKLE-LEAF @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(MerkleLeaf{}))-32]                                                               // NC-SAVEPOINT-MERKLE-LEAF @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-AUDIO-EVENT @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(AudioEvent{}))-32]                                                               // NC-AUDIO-EVENT @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-RING-HEADER @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(RingHeader{}))-384]                                                              // NC-RING-HEADER @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-KEYDIR-ENTRY @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(KeydirEntry{}))-16]                                                              // NC-KEYDIR-ENTRY @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-OP-INFO @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpInfoRaw{}))-64]                                                                // NC-OP-INFO @SIZE size
	_ = [1]struct{}{}[(0)-0]                                                                                          // NC-OP-CTX @SIZE offset
	_ = [1]struct{}{}[(unsafe.Sizeof(OpCtx{}))-24]                                                                    // NC-OP-CTX @SIZE size
	_ = [1]struct{}{}[unsafe.Sizeof(AccountState{})-64]                                                               // AccountState size
	_ = [1]struct{}{}[unsafe.Sizeof(EntityState{})-64]                                                                // EntityState size
	_ = [1]struct{}{}[unsafe.Sizeof(AccountWindowedState{})-64]                                                       // AccountWindowedState size
	_ = [1]struct{}{}[unsafe.Sizeof(TubulinDimerState{})-64]                                                          // TubulinDimerState size
	_ = [1]struct{}{}[unsafe.Sizeof(FraudAuthPayload{})-64]                                                           // FraudAuthPayload size
	_ = [1]struct{}{}[unsafe.Sizeof(LobOrderPayload{})-64]                                                            // LobOrderPayload size
	_ = [1]struct{}{}[unsafe.Sizeof(EcsCommandPayload{})-64]                                                          // EcsCommandPayload size
	_ = [1]struct{}{}[unsafe.Sizeof(ClearingPayload{})-64]                                                            // ClearingPayload size
	_ = [1]struct{}{}[unsafe.Offsetof(SavepointHeader{}.Reserved)-104]                                                // header _reserved
	_ = [1]struct{}{}[unsafe.Offsetof(AccountWindowedState{}.WindowBuckets)-40]                                       // window_buckets
)

var layoutRows = [...]LayoutRow{
	{"NC-WIRE-RECORD", "WR-SEQUENCE-ID", unsafe.Offsetof(WireRecord{}.SequenceID), unsafe.Sizeof(WireRecord{}.SequenceID)},
	{"NC-WIRE-RECORD", "WR-TIMESTAMP-NS", unsafe.Offsetof(WireRecord{}.TimestampNs), unsafe.Sizeof(WireRecord{}.TimestampNs)},
	{"NC-WIRE-RECORD", "WR-DOMAIN-ID", unsafe.Offsetof(WireRecord{}.DomainID), unsafe.Sizeof(WireRecord{}.DomainID)},
	{"NC-WIRE-RECORD", "WR-CATEGORY-CODE", unsafe.Offsetof(WireRecord{}.CategoryCode), unsafe.Sizeof(WireRecord{}.CategoryCode)},
	{"NC-WIRE-RECORD", "WR-STATUS-FLAG", unsafe.Offsetof(WireRecord{}.StatusFlag), unsafe.Sizeof(WireRecord{}.StatusFlag)},
	{"NC-WIRE-RECORD", "WR-LAYOUT-ID", unsafe.Offsetof(WireRecord{}.LayoutID), unsafe.Sizeof(WireRecord{}.LayoutID)},
	{"NC-WIRE-RECORD", "WR-PRIMARY-VALUE", unsafe.Offsetof(WireRecord{}.PrimaryValue), unsafe.Sizeof(WireRecord{}.PrimaryValue)},
	{"NC-WIRE-RECORD", "WR-SECONDARY-VALUE", unsafe.Offsetof(WireRecord{}.SecondaryValue), unsafe.Sizeof(WireRecord{}.SecondaryValue)},
	{"NC-WIRE-RECORD", "WR-PRIMARY-A", unsafe.Offsetof(WireRecord{}.PrimaryValue) + 0, 4},
	{"NC-WIRE-RECORD", "WR-PRIMARY-B", unsafe.Offsetof(WireRecord{}.PrimaryValue) + 4, 4},
	{"NC-WIRE-RECORD", "WR-SECONDARY-C", unsafe.Offsetof(WireRecord{}.SecondaryValue) + 0, 4},
	{"NC-WIRE-RECORD", "WR-SECONDARY-D", unsafe.Offsetof(WireRecord{}.SecondaryValue) + 4, 4},
	{"NC-WIRE-RECORD", "WR-RECORD-CRC32", unsafe.Offsetof(WireRecord{}.RecordCRC32), unsafe.Sizeof(WireRecord{}.RecordCRC32)},
	{"NC-WIRE-RECORD", "WR-RECORD-FLAGS", unsafe.Offsetof(WireRecord{}.RecordFlags), unsafe.Sizeof(WireRecord{}.RecordFlags)},
	{"NC-WIRE-RECORD", "WR-DLQ-OP-INDEX", unsafe.Offsetof(WireRecord{}.DLQOpIndex), unsafe.Sizeof(WireRecord{}.DLQOpIndex)},
	{"NC-WIRE-RECORD", "WR-DLQ-REASON", unsafe.Offsetof(WireRecord{}.DLQReason), unsafe.Sizeof(WireRecord{}.DLQReason)},
	{"NC-WIRE-RECORD", "WR-OP-SCRATCH", unsafe.Offsetof(WireRecord{}.OpScratch), unsafe.Sizeof(WireRecord{}.OpScratch)},
	{"NC-WIRE-RECORD", "WR-OP-SCRATCH-BYTE", unsafe.Offsetof(WireRecord{}.OpScratch) + 0, unsafe.Sizeof(WireRecord{}.OpScratch[0])},
	{"NC-WIRE-RECORD", "WR-PAYLOAD", unsafe.Offsetof(WireRecord{}.Payload), unsafe.Sizeof(WireRecord{}.Payload)},
	{"NC-WIRE-RECORD", "WRF-MERCHANT-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(FraudAuthPayload{}.MerchantID), unsafe.Sizeof(FraudAuthPayload{}.MerchantID)},
	{"NC-WIRE-RECORD", "WRF-TERMINAL-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(FraudAuthPayload{}.TerminalID), unsafe.Sizeof(FraudAuthPayload{}.TerminalID)},
	{"NC-WIRE-RECORD", "WRF-CURRENCY-NUMERIC", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(FraudAuthPayload{}.CurrencyNumeric), unsafe.Sizeof(FraudAuthPayload{}.CurrencyNumeric)},
	{"NC-WIRE-RECORD", "WRF-ENTRY-MODE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(FraudAuthPayload{}.EntryMode), unsafe.Sizeof(FraudAuthPayload{}.EntryMode)},
	{"NC-WIRE-RECORD", "WRF-CARD-PRESENT", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(FraudAuthPayload{}.CardPresent), unsafe.Sizeof(FraudAuthPayload{}.CardPresent)},
	{"NC-WIRE-RECORD", "WRL-ORDER-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.OrderID), unsafe.Sizeof(LobOrderPayload{}.OrderID)},
	{"NC-WIRE-RECORD", "WRL-ORIG-ORDER-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.OrigOrderID), unsafe.Sizeof(LobOrderPayload{}.OrigOrderID)},
	{"NC-WIRE-RECORD", "WRL-TRADER-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.TraderID), unsafe.Sizeof(LobOrderPayload{}.TraderID)},
	{"NC-WIRE-RECORD", "WRL-SIDE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.Side), unsafe.Sizeof(LobOrderPayload{}.Side)},
	{"NC-WIRE-RECORD", "WRL-TIME-IN-FORCE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.TimeInForce), unsafe.Sizeof(LobOrderPayload{}.TimeInForce)},
	{"NC-WIRE-RECORD", "WRL-ORDER-TYPE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.OrderType), unsafe.Sizeof(LobOrderPayload{}.OrderType)},
	{"NC-WIRE-RECORD", "WRL-EXEC-QTY", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.ExecQty), unsafe.Sizeof(LobOrderPayload{}.ExecQty)},
	{"NC-WIRE-RECORD", "WRL-EXEC-PRICE-TICKS", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(LobOrderPayload{}.ExecPriceTicks), unsafe.Sizeof(LobOrderPayload{}.ExecPriceTicks)},
	{"NC-WIRE-RECORD", "WRE-TARGET-TICK", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.TargetTick), unsafe.Sizeof(EcsCommandPayload{}.TargetTick)},
	{"NC-WIRE-RECORD", "WRE-PLAYER-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.PlayerID), unsafe.Sizeof(EcsCommandPayload{}.PlayerID)},
	{"NC-WIRE-RECORD", "WRE-TARGET-ENTITY", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.TargetEntity), unsafe.Sizeof(EcsCommandPayload{}.TargetEntity)},
	{"NC-WIRE-RECORD", "WRE-AMOUNT", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.Amount), unsafe.Sizeof(EcsCommandPayload{}.Amount)},
	{"NC-WIRE-RECORD", "WRE-ENTITY-TYPE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.EntityType), unsafe.Sizeof(EcsCommandPayload{}.EntityType)},
	{"NC-WIRE-RECORD", "WRE-ANIM-STATE", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.AnimState), unsafe.Sizeof(EcsCommandPayload{}.AnimState)},
	{"NC-WIRE-RECORD", "WRE-POS-Z-UM", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.PosZUm), unsafe.Sizeof(EcsCommandPayload{}.PosZUm)},
	{"NC-WIRE-RECORD", "WRE-VEL-Z-MM-S", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(EcsCommandPayload{}.VelZMmS), unsafe.Sizeof(EcsCommandPayload{}.VelZMmS)},
	{"NC-WIRE-RECORD", "WRC-AUTH-SEQUENCE-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(ClearingPayload{}.AuthSequenceID), unsafe.Sizeof(ClearingPayload{}.AuthSequenceID)},
	{"NC-WIRE-RECORD", "WRC-WINDOW-ID", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(ClearingPayload{}.WindowID), unsafe.Sizeof(ClearingPayload{}.WindowID)},
	{"NC-WIRE-RECORD", "WRC-CURRENCY-NUMERIC", unsafe.Offsetof(WireRecord{}.Payload) + unsafe.Offsetof(ClearingPayload{}.CurrencyNumeric), unsafe.Sizeof(ClearingPayload{}.CurrencyNumeric)},
	{"NC-STATE-SLOT", "SSA-TOTAL-SPEND-CENTS", unsafe.Offsetof(AccountState{}.TotalSpendCents), unsafe.Sizeof(AccountState{}.TotalSpendCents)},
	{"NC-STATE-SLOT", "SSA-TX-COUNT", unsafe.Offsetof(AccountState{}.TxCount), unsafe.Sizeof(AccountState{}.TxCount)},
	{"NC-STATE-SLOT", "SSA-LAST-TIMESTAMP-NS", unsafe.Offsetof(AccountState{}.LastTimestampNs), unsafe.Sizeof(AccountState{}.LastTimestampNs)},
	{"NC-STATE-SLOT", "SSA-LAST-GEO-HASH", unsafe.Offsetof(AccountState{}.LastGeoHash), unsafe.Sizeof(AccountState{}.LastGeoHash)},
	{"NC-STATE-SLOT", "SSA-RISK-SPEND", unsafe.Offsetof(AccountState{}.RiskFlags) + 0, unsafe.Sizeof(AccountState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSA-RISK-VELOCITY", unsafe.Offsetof(AccountState{}.RiskFlags) + 1, unsafe.Sizeof(AccountState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSA-RISK-GEO", unsafe.Offsetof(AccountState{}.RiskFlags) + 2, unsafe.Sizeof(AccountState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSE-POS-X-UM", unsafe.Offsetof(EntityState{}.PosXUm), unsafe.Sizeof(EntityState{}.PosXUm)},
	{"NC-STATE-SLOT", "SSE-POS-Y-UM", unsafe.Offsetof(EntityState{}.PosYUm), unsafe.Sizeof(EntityState{}.PosYUm)},
	{"NC-STATE-SLOT", "SSE-VEL-X-MM-S", unsafe.Offsetof(EntityState{}.VelXMmS), unsafe.Sizeof(EntityState{}.VelXMmS)},
	{"NC-STATE-SLOT", "SSE-VEL-Y-MM-S", unsafe.Offsetof(EntityState{}.VelYMmS), unsafe.Sizeof(EntityState{}.VelYMmS)},
	{"NC-STATE-SLOT", "SSE-ROTATION-MRAD", unsafe.Offsetof(EntityState{}.RotationMrad), unsafe.Sizeof(EntityState{}.RotationMrad)},
	{"NC-STATE-SLOT", "SSE-HEALTH", unsafe.Offsetof(EntityState{}.Health), unsafe.Sizeof(EntityState{}.Health)},
	{"NC-STATE-SLOT", "SSE-ENTITY-TYPE", unsafe.Offsetof(EntityState{}.EntityType), unsafe.Sizeof(EntityState{}.EntityType)},
	{"NC-STATE-SLOT", "SSE-ANIM-STATE", unsafe.Offsetof(EntityState{}.AnimState), unsafe.Sizeof(EntityState{}.AnimState)},
	{"NC-STATE-SLOT", "SSE-STATE-FLAGS", unsafe.Offsetof(EntityState{}.StateFlags), unsafe.Sizeof(EntityState{}.StateFlags)},
	{"NC-STATE-SLOT", "SSE-OWNER-PLAYER-ID", unsafe.Offsetof(EntityState{}.OwnerPlayerID), unsafe.Sizeof(EntityState{}.OwnerPlayerID)},
	{"NC-STATE-SLOT", "SSE-LAST-ABILITY-TICK", unsafe.Offsetof(EntityState{}.LastAbilityTick), unsafe.Sizeof(EntityState{}.LastAbilityTick)},
	{"NC-STATE-SLOT", "SSE-POS-Z-UM", unsafe.Offsetof(EntityState{}.PosZUm), unsafe.Sizeof(EntityState{}.PosZUm)},
	{"NC-STATE-SLOT", "SSE-VEL-Z-MM-S", unsafe.Offsetof(EntityState{}.VelZMmS), unsafe.Sizeof(EntityState{}.VelZMmS)},
	{"NC-STATE-SLOT", "SSAW-TOTAL-SPEND-CENTS", unsafe.Offsetof(AccountWindowedState{}.TotalSpendCents), unsafe.Sizeof(AccountWindowedState{}.TotalSpendCents)},
	{"NC-STATE-SLOT", "SSAW-TX-COUNT", unsafe.Offsetof(AccountWindowedState{}.TxCount), unsafe.Sizeof(AccountWindowedState{}.TxCount)},
	{"NC-STATE-SLOT", "SSAW-LAST-TIMESTAMP-NS", unsafe.Offsetof(AccountWindowedState{}.LastTimestampNs), unsafe.Sizeof(AccountWindowedState{}.LastTimestampNs)},
	{"NC-STATE-SLOT", "SSAW-LAST-GEO-HASH", unsafe.Offsetof(AccountWindowedState{}.LastGeoHash), unsafe.Sizeof(AccountWindowedState{}.LastGeoHash)},
	{"NC-STATE-SLOT", "SSAW-RISK-SPEND", unsafe.Offsetof(AccountWindowedState{}.RiskFlags) + 0, unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSAW-RISK-VELOCITY", unsafe.Offsetof(AccountWindowedState{}.RiskFlags) + 1, unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSAW-RISK-GEO", unsafe.Offsetof(AccountWindowedState{}.RiskFlags) + 2, unsafe.Sizeof(AccountWindowedState{}.RiskFlags[0])},
	{"NC-STATE-SLOT", "SSAW-WINDOW-HEAD", unsafe.Offsetof(AccountWindowedState{}.WindowHead), unsafe.Sizeof(AccountWindowedState{}.WindowHead)},
	{"NC-STATE-SLOT", "SSAW-WINDOW-BUCKETS", unsafe.Offsetof(AccountWindowedState{}.WindowBuckets), unsafe.Sizeof(AccountWindowedState{}.WindowBuckets)},
	{"NC-STATE-SLOT", "SST-DISORDER-SEED", unsafe.Offsetof(TubulinDimerState{}.DisorderSeed), unsafe.Sizeof(TubulinDimerState{}.DisorderSeed)},
	{"NC-STATE-SLOT", "SST-FRAME-INDEX", unsafe.Offsetof(TubulinDimerState{}.FrameIndex), unsafe.Sizeof(TubulinDimerState{}.FrameIndex)},
	{"NC-STATE-SLOT", "SST-SITE-PRESENT", unsafe.Offsetof(TubulinDimerState{}.SitePresent), unsafe.Sizeof(TubulinDimerState{}.SitePresent)},
	{"NC-STATE-SLOT", "SST-DIMER-FLAGS", unsafe.Offsetof(TubulinDimerState{}.DimerFlags), unsafe.Sizeof(TubulinDimerState{}.DimerFlags)},
	{"NC-SAVEPOINT-HEADER", "SH-MAGIC", unsafe.Offsetof(SavepointHeader{}.Magic), unsafe.Sizeof(SavepointHeader{}.Magic)},
	{"NC-SAVEPOINT-HEADER", "SH-LAYOUT-VERSION", unsafe.Offsetof(SavepointHeader{}.LayoutVersion), unsafe.Sizeof(SavepointHeader{}.LayoutVersion)},
	{"NC-SAVEPOINT-HEADER", "SH-HEADER-SIZE", unsafe.Offsetof(SavepointHeader{}.HeaderSize), unsafe.Sizeof(SavepointHeader{}.HeaderSize)},
	{"NC-SAVEPOINT-HEADER", "SH-SLOT-SIZE", unsafe.Offsetof(SavepointHeader{}.SlotSize), unsafe.Sizeof(SavepointHeader{}.SlotSize)},
	{"NC-SAVEPOINT-HEADER", "SH-PROFILE-ID", unsafe.Offsetof(SavepointHeader{}.ProfileID), unsafe.Sizeof(SavepointHeader{}.ProfileID)},
	{"NC-SAVEPOINT-HEADER", "SH-CHUNK-SIZE", unsafe.Offsetof(SavepointHeader{}.ChunkSize), unsafe.Sizeof(SavepointHeader{}.ChunkSize)},
	{"NC-SAVEPOINT-HEADER", "SH-CHUNK-COUNT", unsafe.Offsetof(SavepointHeader{}.ChunkCount), unsafe.Sizeof(SavepointHeader{}.ChunkCount)},
	{"NC-SAVEPOINT-HEADER", "SH-SLOT-COUNT", unsafe.Offsetof(SavepointHeader{}.SlotCount), unsafe.Sizeof(SavepointHeader{}.SlotCount)},
	{"NC-SAVEPOINT-HEADER", "SH-EPOCH-ID", unsafe.Offsetof(SavepointHeader{}.EpochID), unsafe.Sizeof(SavepointHeader{}.EpochID)},
	{"NC-SAVEPOINT-HEADER", "SH-INGRESS-REC-OFFSET", unsafe.Offsetof(SavepointHeader{}.IngressRecordOffset), unsafe.Sizeof(SavepointHeader{}.IngressRecordOffset)},
	{"NC-SAVEPOINT-HEADER", "SH-EGRESS-REC-OFFSET", unsafe.Offsetof(SavepointHeader{}.EgressRecordOffset), unsafe.Sizeof(SavepointHeader{}.EgressRecordOffset)},
	{"NC-SAVEPOINT-HEADER", "SH-DLQ-REC-OFFSET", unsafe.Offsetof(SavepointHeader{}.DLQRecordOffset), unsafe.Sizeof(SavepointHeader{}.DLQRecordOffset)},
	{"NC-SAVEPOINT-HEADER", "SH-STATE-ROOT", unsafe.Offsetof(SavepointHeader{}.StateRoot), unsafe.Sizeof(SavepointHeader{}.StateRoot)},
	{"NC-SAVEPOINT-HEADER", "SH-BARRIER-TS-NS", unsafe.Offsetof(SavepointHeader{}.BarrierTimestampNs), unsafe.Sizeof(SavepointHeader{}.BarrierTimestampNs)},
	{"NC-SAVEPOINT-HEADER", "SH-HEADER-CRC32", unsafe.Offsetof(SavepointHeader{}.HeaderCRC32), unsafe.Sizeof(SavepointHeader{}.HeaderCRC32)},
	{"NC-SAVEPOINT-MERKLE-LEAF", "SM-CHUNK-HASH", unsafe.Offsetof(MerkleLeaf{}.ChunkHash), unsafe.Sizeof(MerkleLeaf{}.ChunkHash)},
	{"NC-AUDIO-EVENT", "AE-TICK-ID", unsafe.Offsetof(AudioEvent{}.TickID), unsafe.Sizeof(AudioEvent{}.TickID)},
	{"NC-AUDIO-EVENT", "AE-POS-X-MM", unsafe.Offsetof(AudioEvent{}.PosXMm), unsafe.Sizeof(AudioEvent{}.PosXMm)},
	{"NC-AUDIO-EVENT", "AE-POS-Y-MM", unsafe.Offsetof(AudioEvent{}.PosYMm), unsafe.Sizeof(AudioEvent{}.PosYMm)},
	{"NC-AUDIO-EVENT", "AE-SOUND-PATCH-ID", unsafe.Offsetof(AudioEvent{}.SoundPatchID), unsafe.Sizeof(AudioEvent{}.SoundPatchID)},
	{"NC-AUDIO-EVENT", "AE-PITCH-CENTS", unsafe.Offsetof(AudioEvent{}.PitchOffsetCents), unsafe.Sizeof(AudioEvent{}.PitchOffsetCents)},
	{"NC-AUDIO-EVENT", "AE-GAIN-MILLI-DB", unsafe.Offsetof(AudioEvent{}.GainMilliDb), unsafe.Sizeof(AudioEvent{}.GainMilliDb)},
	{"NC-AUDIO-EVENT", "AE-FLAGS", unsafe.Offsetof(AudioEvent{}.Flags), unsafe.Sizeof(AudioEvent{}.Flags)},
	{"NC-AUDIO-EVENT", "AE-SOURCE-ENTITY-ID", unsafe.Offsetof(AudioEvent{}.SourceEntityID), unsafe.Sizeof(AudioEvent{}.SourceEntityID)},
	{"NC-AUDIO-EVENT", "AE-POS-Z-MM", unsafe.Offsetof(AudioEvent{}.PosZMm), unsafe.Sizeof(AudioEvent{}.PosZMm)},
	{"NC-RING-HEADER", "RH-MAGIC", unsafe.Offsetof(RingHeader{}.Magic), unsafe.Sizeof(RingHeader{}.Magic)},
	{"NC-RING-HEADER", "RH-LAYOUT-VERSION", unsafe.Offsetof(RingHeader{}.LayoutVersion), unsafe.Sizeof(RingHeader{}.LayoutVersion)},
	{"NC-RING-HEADER", "RH-RECORD-SIZE", unsafe.Offsetof(RingHeader{}.RecordSize), unsafe.Sizeof(RingHeader{}.RecordSize)},
	{"NC-RING-HEADER", "RH-CAPACITY", unsafe.Offsetof(RingHeader{}.Capacity), unsafe.Sizeof(RingHeader{}.Capacity)},
	{"NC-RING-HEADER", "RH-PRODUCER-CURSOR", unsafe.Offsetof(RingHeader{}.ProducerCursor), unsafe.Sizeof(RingHeader{}.ProducerCursor)},
	{"NC-RING-HEADER", "RH-CONSUMER-CURSOR", unsafe.Offsetof(RingHeader{}.ConsumerCursor), unsafe.Sizeof(RingHeader{}.ConsumerCursor)},
	{"NC-KEYDIR-ENTRY", "KD-EXTERNAL-KEY", unsafe.Offsetof(KeydirEntry{}.ExternalKey), unsafe.Sizeof(KeydirEntry{}.ExternalKey)},
	{"NC-KEYDIR-ENTRY", "KD-SLOT-INDEX", unsafe.Offsetof(KeydirEntry{}.SlotIndex), unsafe.Sizeof(KeydirEntry{}.SlotIndex)},
	{"NC-KEYDIR-ENTRY", "KD-STATE", unsafe.Offsetof(KeydirEntry{}.State), unsafe.Sizeof(KeydirEntry{}.State)},
	{"NC-OP-INFO", "OI-ABI-VERSION", unsafe.Offsetof(OpInfoRaw{}.ABIVersion), unsafe.Sizeof(OpInfoRaw{}.ABIVersion)},
	{"NC-OP-INFO", "OI-LAYOUT-ID", unsafe.Offsetof(OpInfoRaw{}.LayoutID), unsafe.Sizeof(OpInfoRaw{}.LayoutID)},
	{"NC-OP-INFO", "OI-PROFILE-ID", unsafe.Offsetof(OpInfoRaw{}.ProfileID), unsafe.Sizeof(OpInfoRaw{}.ProfileID)},
	{"NC-OP-INFO", "OI-OWNED-SLOT-BYTES", unsafe.Offsetof(OpInfoRaw{}.OwnedSlotBytes), unsafe.Sizeof(OpInfoRaw{}.OwnedSlotBytes)},
	{"NC-OP-INFO", "OI-ALGEBRA-FLAGS", unsafe.Offsetof(OpInfoRaw{}.AlgebraFlags), unsafe.Sizeof(OpInfoRaw{}.AlgebraFlags)},
	{"NC-OP-INFO", "OI-OWNED-SCRATCH", unsafe.Offsetof(OpInfoRaw{}.OwnedScratchBytes), unsafe.Sizeof(OpInfoRaw{}.OwnedScratchBytes)},
	{"NC-OP-INFO", "OI-NAME", unsafe.Offsetof(OpInfoRaw{}.Name), unsafe.Sizeof(OpInfoRaw{}.Name)},
	{"NC-OP-CTX", "OC-EPOCH-ID", unsafe.Offsetof(OpCtx{}.EpochID), unsafe.Sizeof(OpCtx{}.EpochID)},
	{"NC-OP-CTX", "OC-OP-INDEX", unsafe.Offsetof(OpCtx{}.OpIndex), unsafe.Sizeof(OpCtx{}.OpIndex)},
	{"NC-OP-CTX", "OC-OP-COUNT", unsafe.Offsetof(OpCtx{}.OpCount), unsafe.Sizeof(OpCtx{}.OpCount)},
	{"NC-OP-CTX", "OC-ABI-VERSION", unsafe.Offsetof(OpCtx{}.ABIVersion), unsafe.Sizeof(OpCtx{}.ABIVersion)},
	{"NC-WIRE-RECORD", "@SIZE", 0, unsafe.Sizeof(WireRecord{})},
	{"NC-STATE-SLOT", "@SIZE", 0, unsafe.Sizeof(StateSlot{})},
	{"NC-SAVEPOINT-HEADER", "@SIZE", 0, unsafe.Sizeof(SavepointHeader{})},
	{"NC-SAVEPOINT-MERKLE-LEAF", "@SIZE", 0, unsafe.Sizeof(MerkleLeaf{})},
	{"NC-AUDIO-EVENT", "@SIZE", 0, unsafe.Sizeof(AudioEvent{})},
	{"NC-RING-HEADER", "@SIZE", 0, unsafe.Sizeof(RingHeader{})},
	{"NC-KEYDIR-ENTRY", "@SIZE", 0, unsafe.Sizeof(KeydirEntry{})},
	{"NC-OP-INFO", "@SIZE", 0, unsafe.Sizeof(OpInfoRaw{})},
	{"NC-OP-CTX", "@SIZE", 0, unsafe.Sizeof(OpCtx{})},
}

// LayoutListing is every fields.txt row, in fields.txt order, computed from this binding with
// unsafe.Offsetof and unsafe.Sizeof.
// @spec NC-LIB-ABI-009, NC-LIB-CONF-001
func LayoutListing() []LayoutRow { return layoutRows[:] }
