const borsh =require("borsh");

class MyStruct{
    constructor(f){
        this.x=f.x;
        this.y=f.y;
        this.z=f.z;
    }
}

const schema = new Map([
    [MyStruct,{kind:'struct',fields:[['x','u8'],['y','u8'],['z','string']]}]
])

const value= new MyStruct({
    x:25,
    y:24,
    z:'qwerr'
})
const buff=borsh.serialize(schema,value)
 console.log(buff)