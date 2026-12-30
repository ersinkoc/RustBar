(module
  (memory (export "memory") 1)
  (data (i32.const 0) "{\"version\":1,\"title\":\"Peak usage\",\"detail\":\"CPU / RAM max\",\"value\":\"00%\"}")
  (func (export "render") (param i64 i32 i32) (result i32)
    (local $v i32)
    local.get 1 local.get 2 local.get 1 local.get 2 i32.gt_s select local.set $v
    local.get $v i32.const 100 i32.eq
    if
      i32.const 68 i32.const 49 i32.store8
      i32.const 70 i32.const 48 i32.store8
      i32.const 71 i32.const 37 i32.store8
      i32.const 72 i32.const 34 i32.store8
      i32.const 73 i32.const 125 i32.store8
      i32.const 74 return
    end
    i32.const 68 local.get $v i32.const 10 i32.div_u i32.const 48 i32.add i32.store8
    i32.const 69 local.get $v i32.const 10 i32.rem_u i32.const 48 i32.add i32.store8
    i32.const 73))
