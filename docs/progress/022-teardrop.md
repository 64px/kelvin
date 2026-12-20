# 022 teardrops

A board designer can enable T-junction fillets once in Board Setup or add and remove them across the board in Set Teardrops. Keep the board-wide scope clear beside the control. KiCad removes these fillets on refill.

The parked branch includes the planned main baseline 620a30841 via ea104ba46. The two later main commits at pickup only update orchestration notes. The previous lane left an unbuilt UI at 869d41286. PC seat-eng2 was still running its teardrop tests at pickup. Evidence goes to ~/kelvin-build/022/teardrop/.

Open checks include setup on and off, reopening mixed copper, KiCad DRC and forced saves on five QA boards, before and after scenes, focused tests and 0.2.2 gates. The parked notes claim UUIDs survive a save, but format_zone omits them on all teardrops. The commit hook also checks for a Project picker before the engine creates that picker.
