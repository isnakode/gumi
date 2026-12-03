## Note - Project end

Making new language is not worth it, it has thousand of cases to handle, especially on parsing phase(i hate parser so much), but hey, i learn many new thing recently like:
- memory is just array of byte
- pointer is basically index for those bytes
- allocation is just asking OS for memory
- lexing is just cutting text to token
- there is JIT and AOT, Virtual machine, bytecode, command pattern and so on

so, this is it, i don't continue this project anymore

## Custom Indonesian based programming language

## SPEC

### variable

use `isi` keyword to make a variable

```
isi nama = "isnaini
isi umur = 24
```

variable can be re-assigned by calling its name without `isi`

```
nama = "budi"
umur = 20
```

### arithmetic

you can do all arithmetic operation

|symbol|operation|
|:---:|---|
|+|increment|
|-|decrement|
|*|multiply|
|/|divide|
|%|modulo|

```
isi uang = 2000
isi uangAldo = uang + 5000

bilang(uangAldo) // 7000
```

and you can re-assign with `=` suffix

|symbol|operation|
|:---:|---|
|+=|increment|
|-=|decrement|
|*=|multiply|
|/=|divide|
|%=|modulo|

```
// instead of
isi uang = 2000
uang = uang + 5000

// use
isi uang = 2000
uang += 5000

bilang(uang) // 7000
```

### Comparation

Comparation always result `iya` or `tidak`

|symbol|operation|
|:---:|---|
|>|bigger than|
|>=|bigger than or rqual|
|<|less than|
|<=|less than or equal|
|==|is same|
|!=|is different|

```
let age = 20

bilang(age == 20) // iya
```

### Branching

use `kalo` for doing thing based on some condition

```
let harga = 500

kalo uang > harga {
  bilang("beli")
}
```

you can also chain it with `tapi kalo` for addtional condition and `tapi` for the rest of condition


```
let harga = 5000

kalo uang > harga {
  bilang("mana kembalian?")
} tapi kalo uang == harga {
  bilang("pas")
} tapi {
  bilang("yah kurang)
}
```

### Looping

Loop is a way to repeat task

```
// instead of
bilang("ulang")
bilang("ulang")
bilang("ulang")

// you can use
ulang 3 {
  bilang("ulang")
}
```

you can also use step with `tiap`

```
ulang i: 10 tiap 2 {
  bilang("amgka ke-${i})
}
```

