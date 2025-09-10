## 关于
> com2tcp可用于远程串口调试;包含服务端子程序与客户端子程序;

> 服务端子程序：在服务端运行，把串口通信到TCP通信，遵循串口通信规则，只支持一个TCP客户端连接

> 客户端子程序：在客户端运行，连接服务端并把TCP通信转换到本地串口通信
## 使用说明
### 本机调试可用虚拟串口工具
打开虚拟串口工具
![virtual-serial-port](./resources/virtual-serial-port.png)
### 运行服务端
```shell
make run-server
```
![run-server](./resources/run-server.png)

### 运行客户端
```shell
make run-client
```
![run-client](./resources/run-client.png)

### 测试
通过串口工具进行收发测试,两端都能正常接收到数据
![test](./resources/test.png)