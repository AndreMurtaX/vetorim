use vetorim_bytecode::{Op, Program, Term};
pub fn is_collect(i: &Program) -> bool {
    i.is_collect()
}
pub use vetorim_bytecode::TransformField;
#[derive(Clone, Copy)]
pub enum TreeAction {
    Play,
    Pause,
    Reset,
}
pub trait Host {
    fn input_text(&self, id: &str) -> String;
    fn slider(&self, id: &str) -> u8;
    fn set_slider(&mut self, id: &str, value: u8);
    fn set_label(&mut self, id: &str, value: &str);
    fn select_choice(&mut self, id: &str);
    fn activate_scene(&mut self, id: &str);
    fn video(&mut self, id: &str, action: TreeAction);
    fn sound(&mut self, id: &str, start: bool);
    fn control_tree(&mut self, id: &str, action: TreeAction);
    fn transform_value(&self, id: &str, field: TransformField) -> f64;
    fn set_transform_value(&mut self, id: &str, field: TransformField, value: f64);
    fn text(&self, id: &str) -> &str;
    fn set_text(&mut self, id: &str, value: String);
    fn overlaps(&self, a: &str, b: &str) -> bool;
    fn move_by(&mut self, id: &str, dx: i32, dy: i32);
    fn local_enabled(&self, id: &str) -> bool;
    fn set_enabled(&mut self, id: &str, enabled: bool);
    fn local_visible(&self, id: &str) -> bool;
    fn set_visible(&mut self, id: &str, visible: bool);
    fn alpha(&self, id: &str) -> f64;
    fn set_alpha(&mut self, id: &str, value: f64);
    fn coordinate(&self, id: &str, y: bool) -> f64;
    fn set_coordinate(&mut self, id: &str, y: bool, value: f64);
    fn number(&self, id: &str) -> f64;
    fn set_number(&mut self, id: &str, value: f64);
    fn counter(&self, id: &str) -> i32;
    fn set_counter(&mut self, id: &str, value: i32);
    fn flag(&self, id: &str) -> bool;
    fn set_flag(&mut self, id: &str, value: bool);
    fn running(&self, id: &str) -> bool;
    fn set_running(&mut self, id: &str, running: bool);
    fn collect(&mut self, id: &str);
    fn reverse(&mut self, id: &str);
    fn reset(&mut self, id: &str);
}
// Always consume the full validated prefix tree. Skipped operands never read the host.
fn evaluate(terms: &mut std::slice::Iter<'_, Term>, active: bool, host: &impl Host) -> bool {
    match terms.next().expect("validated condition") {
        Term::Number(left, test, rhs) => {
            active
                && test.matches(
                    host.number(left),
                    match rhs {
                        vetorim_bytecode::NumberOperand::Field(right) => host.number(right),
                        vetorim_bytecode::NumberOperand::Constant(n) => n.value(),
                    },
                )
        }
        Term::TextEqual(id, rhs) => active && host.text(id) == host.text(rhs),
        Term::TextMatches(id, rhs) => active && host.text(id) == rhs,
        Term::Equal(id, n) => active && host.counter(id) == *n,
        Term::AtLeast(id, n) => active && host.counter(id) >= *n,
        Term::CountersEqual(a, b) => active && host.counter(a) == host.counter(b),
        Term::CounterAtLeast(a, b) => active && host.counter(a) >= host.counter(b),
        Term::Flag(id) => active && host.flag(id),
        Term::Overlap(a, b) => active && host.overlaps(a, b),
        Term::Enabled(id) => active && host.local_enabled(id),
        Term::Visible(id) => active && host.local_visible(id),
        Term::Playing(id) => active && host.running(id),
        Term::Not => !evaluate(terms, active, host),
        Term::And => {
            let left = evaluate(terms, active, host);
            let right = evaluate(terms, active && left, host);
            left && right
        }
        Term::Or => {
            let left = evaluate(terms, active, host);
            let right = evaluate(terms, active && !left, host);
            left || right
        }
    }
}
fn active_mask(program: &Program, host: &dyn Host, mask: u32, number: bool) -> u32 {
    let Some(id) = program.bound(mask, number) else {
        return mask;
    };
    let mut rest = mask;
    for _ in 0..host.counter(id).clamp(0, 32) {
        if rest == 0 {
            break;
        }
        rest &= rest - 1;
    }
    mask ^ rest
}
fn write_mask(program: &Program, host: &mut impl Host, mask: u32, number: bool, push: bool) -> u32 {
    let active = active_mask(program, host, mask, number);
    if !push {
        return active;
    }
    let free = mask ^ active;
    if free == 0 {
        return 0;
    }
    let Some(id) = program.bound(mask, number) else {
        return 0;
    };
    host.set_counter(id, active.count_ones() as i32 + 1);
    free.isolate_lowest_one()
}
pub fn execute<H: Host>(host: &mut H, i: &Program) {
    let use_primary = i.flag_target().is_none_or(|id| host.flag(id))
        && i.playing_target().is_none_or(|id| host.running(id))
        && i.expression()
            .is_none_or(|t| evaluate(&mut t.iter(), true, host));
    let resolve = |host: &dyn Host, mask: u32, index: i32| {
        let mask = active_mask(i, host, mask, false);
        let n = usize::try_from(index).ok()?;
        i.counters()
            .iter()
            .enumerate()
            .filter(|(slot, _)| mask & (1 << slot) != 0)
            .nth(n)
            .map(|(_, counter)| counter.name.as_str())
    };
    let element = |host: &dyn Host, mask: u32, index: i32| {
        let mask = active_mask(i, host, mask, true);
        let n = usize::try_from(index).ok()?;
        i.numbers()
            .iter()
            .enumerate()
            .filter(|(slot, _)| mask & (1 << slot) != 0)
            .nth(n)
            .map(|(_, field)| field.name.as_str())
    };
    let number_at = |host: &dyn Host, slot: u8, mask: u32| -> Option<f64> {
        let field = |slot: u8, mask: u32| {
            let source = if mask == 0 {
                &i.numbers()[usize::from(slot)].name
            } else {
                element(
                    host,
                    mask,
                    host.counter(&i.counters()[usize::from(slot)].name),
                )?
            };
            Some(host.number(source))
        };
        if slot != vetorim_bytecode::FORMULA_SLOT {
            return field(slot, mask);
        }
        let mut stack = [0.0f64; 64];
        let mut top = 0;
        for step in &i.formulas()[mask as usize] {
            use vetorim_bytecode::Step::*;
            let value = match *step {
                Literal { value } => value.value(),
                Field { slot, mask } => field(slot, mask)?,
                Abs {} => {
                    top -= 1;
                    stack[top].abs()
                }
                Neg {} => {
                    top -= 1;
                    -stack[top]
                }
                op => {
                    top -= 2;
                    let (left, right) = (stack[top], stack[top + 1]);
                    match op {
                        Add {} => left + right,
                        Sub {} => left - right,
                        Min {} => vetorim_bytecode::extremum(left, right, false),
                        Max {} => vetorim_bytecode::extremum(left, right, true),
                        Mul {} => left * right,
                        Div {} => left / right,
                        _ => unreachable!(),
                    }
                }
            };
            if !value.is_finite() {
                return None;
            }
            stack[top] = value;
            top += 1;
        }
        Some(stack[0])
    };
    let apply = |host: &mut H, op: Op, id: &str| match op {
        Op::Repeat { .. } => unreachable!("loop headers are handled by the dispatcher"),
        Op::Text(write) => {
            let slot = usize::from(write.slot);
            let rhs = if write.literal {
                i.literals()[slot].as_str()
            } else {
                host.text(&i.texts()[slot].name)
            };
            let prefix = if write.append { host.text(id) } else { "" };
            if prefix.len() + rhs.len() <= vetorim_bytecode::TEXT_BYTES {
                let mut result = prefix.to_owned();
                result.push_str(rhs);
                host.set_text(id, result);
            }
        }
        Op::TextLength(slot) => {
            let size = host
                .text(&i.texts()[usize::from(slot)].name)
                .chars()
                .count();
            host.set_counter(id, size as i32);
        }
        Op::Array(action) => {
            use vetorim_bytecode::ArrayOp;
            let selected = |mask: u32| (0..32usize).filter(move |slot| mask & (1 << slot) != 0);
            match action {
                ArrayOp::Empty {} => {}
                ArrayOp::Take { mask, number } => {
                    let active = active_mask(i, host, mask, number);
                    if let Some(slot) = selected(active).next_back()
                        && let Some(length) = i.bound(mask, number)
                    {
                        if number {
                            let value = host.number(&i.numbers()[slot].name);
                            host.set_number(id, value);
                        } else {
                            let value = host.counter(&i.counters()[slot].name);
                            host.set_counter(id, value);
                        }
                        host.set_counter(length, active.count_ones() as i32 - 1);
                    }
                }
                ArrayOp::Shrink {
                    mask,
                    number,
                    clear,
                } => {
                    if let Some(id) = i.bound(mask, number) {
                        let n = host.counter(id);
                        if n > 0 {
                            host.set_counter(id, if clear { 0 } else { n - 1 });
                        }
                    }
                }
                ArrayOp::Reverse { mask, number } => {
                    let mask = active_mask(i, host, mask, number);
                    for (l, r) in selected(mask)
                        .zip(selected(mask).rev())
                        .take(mask.count_ones() as usize / 2)
                    {
                        if number {
                            let (a, b) = (&i.numbers()[l].name, &i.numbers()[r].name);
                            let (x, y) = (host.number(a), host.number(b));
                            host.set_number(a, y);
                            host.set_number(b, x);
                        } else {
                            let (a, b) = (&i.counters()[l].name, &i.counters()[r].name);
                            let (x, y) = (host.counter(a), host.counter(b));
                            host.set_counter(a, y);
                            host.set_counter(b, x);
                        }
                    }
                }
                ArrayOp::FillInt {
                    push,
                    mask,
                    field,
                    operand,
                    read,
                } => {
                    let mut n = if field {
                        host.counter(&i.counters()[operand as usize].name)
                    } else {
                        operand
                    };
                    if read != 0 {
                        let Some(source) = resolve(host, read, n) else {
                            return;
                        };
                        n = host.counter(source);
                    }
                    for k in selected(write_mask(i, host, mask, false, push)) {
                        host.set_counter(&i.counters()[k].name, n);
                    }
                }
                ArrayOp::FillNumber {
                    push,
                    mask,
                    slot,
                    literal,
                    read,
                } => {
                    let n = if slot == u8::MAX {
                        literal.value()
                    } else {
                        let Some(value) = number_at(host, slot, read) else {
                            return;
                        };
                        value
                    };
                    for k in selected(write_mask(i, host, mask, true, push)) {
                        host.set_number(&i.numbers()[k].name, n);
                    }
                }
            }
        }
        Op::Shift { x, y } => {
            use vetorim_bytecode::Axis;
            let distance = |axis| {
                let n = match axis {
                    Axis::Pixels { value } => value,
                    Axis::Counter { slot, mask } => {
                        let n = host.counter(&i.counters()[usize::from(slot)].name);
                        if mask == 0 {
                            n
                        } else {
                            host.counter(resolve(host, mask, n)?)
                        }
                    }
                    Axis::Rounded { slot, method, mask } => {
                        method.to_int(number_at(host, slot, mask)?)?
                    }
                };
                (-10000..=10000).contains(&n).then_some(n)
            };
            if let (Some(dx), Some(dy)) = (distance(x), distance(y)) {
                host.move_by(id, dx, dy);
            }
        }
        Op::ReadPosition { slot, y } => {
            host.set_number(&i.numbers()[usize::from(slot)].name, host.coordinate(id, y));
        }
        Op::ReadInput(slot) => {
            host.set_text(&i.texts()[usize::from(slot)].name, host.input_text(id))
        }
        Op::SetSlider(n) => host.set_slider(id, n),
        Op::ReadSlider(slot) => host.set_counter(
            &i.counters()[usize::from(slot)].name,
            i32::from(host.slider(id)),
        ),
        Op::ReadAlpha(slot) => {
            host.set_number(&i.numbers()[usize::from(slot)].name, host.alpha(id))
        }
        Op::ReadTransform { field, slot } => host.set_number(
            &i.numbers()[usize::from(slot)].name,
            host.transform_value(id, field),
        ),
        Op::Transform { value: n, .. }
        | Op::Numeric(n)
        | Op::Alpha(n)
        | Op::Position { value: n, .. } => {
            use vetorim_bytecode::Calculation::*;
            let id = if n.write == 0 {
                id
            } else {
                let Some(name) = element(host, n.write, host.counter(id)) else {
                    return;
                };
                name
            };
            let rhs = if n.slot == u8::MAX {
                n.literal.value()
            } else {
                let Some(value) = number_at(host, n.slot, n.read) else {
                    return;
                };
                value
            };
            let lhs = || match op {
                Op::Transform { field, .. } => host.transform_value(id, field),
                Op::Alpha(_) => host.alpha(id),
                Op::Position { y, .. } => host.coordinate(id, y),
                _ => host.number(id),
            };
            let value = match n.kind {
                Set => rhs,
                Add => lhs() + rhs,
                Sub => lhs() - rhs,
                Mul => lhs() * rhs,
                Div => lhs() / rhs,
                Round | Floor | Ceil => {
                    if let Some(value) = n.kind.to_int(rhs) {
                        host.set_counter(id, value);
                    }
                    return;
                }
            };
            if value.is_finite() {
                if let Op::Transform { field, .. } = op {
                    host.set_transform_value(id, field, value)
                } else if matches!(op, Op::Alpha(_)) {
                    host.set_alpha(id, value)
                } else if let Op::Position { y, .. } = op {
                    host.set_coordinate(id, y, value)
                } else {
                    host.set_number(id, value)
                }
            }
        }
        Op::Indexed(access) => {
            let destination = if access.write == 0 {
                id
            } else {
                let Some(name) = resolve(host, access.write, host.counter(id)) else {
                    return;
                };
                name
            };
            let mut rhs = if access.field {
                host.counter(&i.counters()[access.operand as usize].name)
            } else {
                access.operand
            };
            if access.read != 0 {
                let Some(name) = resolve(host, access.read, rhs) else {
                    return;
                };
                rhs = host.counter(name);
            }
            let value = if access.add {
                host.counter(destination).wrapping_add(rhs)
            } else if access.subtract {
                host.counter(destination).wrapping_sub(rhs)
            } else {
                rhs
            };
            host.set_counter(destination, value);
        }
        Op::MoveBy { dx, dy } => host.move_by(id, dx, dy),
        Op::SetTrue => host.set_flag(id, true),
        Op::SetFalse => host.set_flag(id, false),
        Op::Increment => host.set_counter(id, host.counter(id).wrapping_add(1)),
        Op::Decrement => host.set_counter(id, host.counter(id).wrapping_sub(1)),
        Op::Zero => host.set_counter(id, 0),
        Op::SetInt(value) => host.set_counter(id, value),
        Op::AddInt(delta) => host.set_counter(id, host.counter(id).wrapping_add(delta)),
        Op::CopyField(slot) | Op::AddField(slot) | Op::SubField(slot) => {
            let rhs = host.counter(&i.counters()[usize::from(slot)].name);
            let value = match op {
                Op::AddField(_) => host.counter(id).wrapping_add(rhs),
                Op::SubField(_) => host.counter(id).wrapping_sub(rhs),
                _ => rhs,
            };
            host.set_counter(id, value);
        }
        Op::Flip => host.set_flag(id, !host.flag(id)),
        Op::VisibleIf { slot, test, value } => {
            let current = host.counter(&i.counters()[usize::from(slot)].name);
            host.set_visible(id, test.matches(current, value));
        }
        Op::Enable => host.set_enabled(id, true),
        Op::Disable => host.set_enabled(id, false),
        Op::ToggleEnabled => host.set_enabled(id, !host.local_enabled(id)),
        Op::Show => host.set_visible(id, true),
        Op::Hide => host.set_visible(id, false),
        Op::ToggleVisible => host.set_visible(id, !host.local_visible(id)),
        Op::Collect => host.collect(id),
        Op::Label(slot) => host.set_label(id, &i.literals()[usize::from(slot)]),
        Op::SelectChoice => host.select_choice(id),
        Op::ActivateScene => host.activate_scene(id),
        Op::PlayVideo => host.video(id, TreeAction::Play),
        Op::PauseVideo => host.video(id, TreeAction::Pause),
        Op::ResetVideo => host.video(id, TreeAction::Reset),
        Op::StartSound | Op::StopSound => host.sound(id, op == Op::StartSound),
        Op::PlayTree => host.control_tree(id, TreeAction::Play),
        Op::PauseTree => host.control_tree(id, TreeAction::Pause),
        Op::ResetTree => host.control_tree(id, TreeAction::Reset),
        Op::Reverse => host.reverse(id),
        Op::Reset => host.reset(id),
        Op::Play => host.set_running(id, true),
        Op::Pause => host.set_running(id, false),
        Op::Toggle => host.set_running(id, !host.running(id)),
    };
    let mut calls = i.instructions().filter(|_| use_primary).chain(
        i.otherwise()
            .iter()
            .filter(|_| !use_primary)
            .map(|c| (c.op, c.target.as_str())),
    );
    while let Some((op, id)) = calls.next() {
        if let Op::Repeat { span, field, limit } = op {
            let n = if field {
                host.counter(&i.counters()[usize::from(limit)].name)
            } else {
                i32::from(limit)
            };
            if (1..=32).contains(&n) {
                for index in 0..n {
                    host.set_counter(id, index);
                    for (step, target) in calls.clone().take(usize::from(span)) {
                        apply(host, step, target);
                    }
                }
            }
            calls.nth(usize::from(span) - 1);
        } else {
            apply(host, op, id);
        }
    }
}

#[test]
fn compound_short_circuit() {
    struct Probe(std::cell::RefCell<Vec<String>>);
    impl Host for Probe {
        fn input_text(&self, _: &str) -> String {
            unreachable!()
        }
        fn slider(&self, _: &str) -> u8 {
            unreachable!()
        }
        fn set_slider(&mut self, _: &str, _: u8) {
            unreachable!()
        }
        fn set_label(&mut self, _: &str, _: &str) {
            unreachable!()
        }
        fn select_choice(&mut self, _: &str) {
            unreachable!()
        }
        fn activate_scene(&mut self, _: &str) {
            unreachable!()
        }
        fn video(&mut self, _: &str, _: TreeAction) {
            unreachable!()
        }
        fn sound(&mut self, _: &str, _: bool) {
            unreachable!()
        }
        fn control_tree(&mut self, _: &str, _: TreeAction) {
            unreachable!()
        }
        fn transform_value(&self, _: &str, _: TransformField) -> f64 {
            unreachable!()
        }
        fn set_transform_value(&mut self, _: &str, _: TransformField, _: f64) {
            unreachable!()
        }
        fn text(&self, _: &str) -> &str {
            unreachable!()
        }
        fn set_text(&mut self, _: &str, _: String) {
            unreachable!()
        }
        fn alpha(&self, _: &str) -> f64 {
            unreachable!()
        }
        fn set_alpha(&mut self, _: &str, _: f64) {
            unreachable!()
        }
        fn coordinate(&self, _: &str, _: bool) -> f64 {
            unreachable!()
        }
        fn set_coordinate(&mut self, _: &str, _: bool, _: f64) {
            unreachable!()
        }
        fn number(&self, _: &str) -> f64 {
            unreachable!()
        }
        fn set_number(&mut self, _: &str, _: f64) {
            unreachable!()
        }
        fn overlaps(&self, _: &str, _: &str) -> bool {
            panic!("read a skipped overlap")
        }
        fn move_by(&mut self, _: &str, _: i32, _: i32) {
            unreachable!()
        }
        fn local_enabled(&self, _: &str) -> bool {
            panic!("read a skipped button")
        }
        fn set_enabled(&mut self, _: &str, _: bool) {
            unreachable!()
        }
        fn local_visible(&self, _: &str) -> bool {
            unreachable!()
        }
        fn set_visible(&mut self, _: &str, _: bool) {
            unreachable!()
        }
        fn counter(&self, _: &str) -> i32 {
            panic!("read a skipped counter")
        }
        fn set_counter(&mut self, _: &str, _: i32) {
            unreachable!()
        }
        fn flag(&self, id: &str) -> bool {
            self.0.borrow_mut().push(id.to_owned());
            id == "yes"
        }
        fn running(&self, _: &str) -> bool {
            panic!("read a skipped track")
        }
        fn set_running(&mut self, _: &str, _: bool) {
            unreachable!()
        }
        fn set_flag(&mut self, _: &str, _: bool) {
            unreachable!()
        }
        fn collect(&mut self, _: &str) {
            unreachable!()
        }
        fn reverse(&mut self, _: &str) {
            unreachable!()
        }
        fn reset(&mut self, _: &str) {
            unreachable!()
        }
    }
    let probe = Probe(Default::default());
    let terms = [
        Term::Or,
        Term::And,
        Term::Flag("no".into()),
        Term::Not,
        Term::Playing("skipped".into()),
        Term::Or,
        Term::Flag("yes".into()),
        Term::And,
        Term::And,
        Term::And,
        Term::Overlap("first".into(), "second".into()),
        Term::And,
        Term::Enabled("disabled".into()),
        Term::Visible("hidden".into()),
        Term::And,
        Term::CountersEqual("a".into(), "b".into()),
        Term::And,
        Term::CounterAtLeast("a".into(), "b".into()),
        Term::Equal("hidden".into(), 0),
        Term::Playing("skipped".into()),
    ];
    let mut tokens = terms.iter();
    assert!(evaluate(&mut tokens, true, &probe));
    assert_eq!(tokens.count(), 0);
    assert_eq!(*probe.0.borrow(), ["no", "yes"]);
}
