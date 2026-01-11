# STM emulation using renode
stm chip emulation from home! 

# Instructions
You need renode and mono (.NET implementation)

1. `brew install mono`

2. Download renode build from https://github.com/renode/renode/#Installation

3. mv Renode.app -> /Applications

4. Add `alias renode='mono /Applications/Renode.app/Contents/MacOS/bin/Renode.exe'`to `.zshrc` for easy renode cmd


## To run 
`renode`

Once in the `(monitor)` shell: `i @ stm32-uart.resc`

