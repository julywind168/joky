use super::*;
use crate::vm::VmMode;

const SOURCE: &str = r#"import joky/domain
import joky/array.{type Array}
struct Data { values:Array<Int32>, text:String }
struct Counter { n:Int32 }
fn data(n:Int32)->Data {
    var values=Array.new::<Int32>()
    var i=0
    while i<n {values.push(i); i+=1}
    Data{values:values,text:"shared"}
}
fn counter(n:Int32)->Counter {Counter{n:n}}
fn read(s:&Counter)->Int32 {s.n}
fn size(s:&Data)->Int32 {s.values.len().to_i32()!}
fn operation(a:domain.WriteHandle<Data>, b:domain.ReadHandle<Counter>) @suspends -> Int32 {
    when "update" (mut a,b) { a.values[0] = b.n; a.values.get(0)! }
}
"#;
const UPDATE: &str = "$when/named/4:main/9:operation/6:757064617465";

#[test]
fn state_domains_when_large_write_root_keeps_its_storage_under_a_tight_budget() {
    for mode in [VmMode::Jit, VmMode::Interpreter] {
        let mut vm = VmEngine::with_mode(mode);
        vm.load_source(SOURCE).unwrap();
        let data = vm
            .create_domain("data", &[InstanceValue::Int32(16384)])
            .unwrap();
        let counter = vm
            .create_domain("counter", &[InstanceValue::Int32(7)])
            .unwrap();
        let handle = data.write_handle();
        let pointer = || {
            vm.domains
                .borrow()
                .get(handle)
                .unwrap()
                .root
                .as_ref()
                .unwrap()
                .scalar_pointer()
        };
        let original = pointer();
        let output = Rc::new(RefCell::new(vec![0]));
        let mut request = submit_values(
            &vm.domains,
            &[handle, counter.read_handle()],
            vm.current.as_ref().unwrap(),
            UPDATE,
            vec![],
            ValueOutput {
                words: output.clone(),
                snapshot: false,
            },
            vm.interpreter_limits(),
        )
        .unwrap();
        let budget = vm.domains.borrow().budget.clone();
        budget.limit.set(budget.bytes.get() + 16384);
        vm.poll_tasks(10000).unwrap();
        assert!(matches!(
            request.take_result(),
            Some(DomainOutcome::Value(_))
        ));
        assert_eq!(*output.borrow(), [7]);
        assert_eq!(
            vm.domains
                .borrow()
                .get(handle)
                .unwrap()
                .root
                .as_ref()
                .unwrap()
                .scalar_pointer(),
            original
        );
        assert_eq!(vm.domain_revision(handle).unwrap(), 1);
        assert_eq!(vm.domain_revision(counter.read_handle()).unwrap(), 0);
        drop((data, counter));
        assert_eq!(vm.domains.borrow().usage(), (0, 0, 0, 0));
    }
}
