# Import necessary libraries
import time
import numpy as np
import matplotlib.pyplot as plt

# Uncomment one of the following lines depending on your setup

# If you are using the real car, uncomment the next line and comment the simulator line
from serial import Serial

# If you are using the simulator, uncomment the next line and comment the real car line
#from KITT_Simulator.serial_simulator import Serial


serial = Serial('/dev/rfcomm0', 115200)

time.sleep(1)

serial.write(b'Sd\n')

while True:
    print(serial.read())

serial.close()