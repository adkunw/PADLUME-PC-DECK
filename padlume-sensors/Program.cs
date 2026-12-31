using System;
using System.Text.Json;
using System.Threading;
using LibreHardwareMonitor.Hardware;

var computer = new Computer
{
    IsCpuEnabled = true,
    IsGpuEnabled = true,
    IsMotherboardEnabled = true
};

computer.Open();

while (true)
{
    float? cpuTemp = null;
    float? gpuTemp = null;
    float? gpuUsage = null;

    foreach (var hardware in computer.Hardware)
    {
        hardware.Update();

        if (hardware.HardwareType == HardwareType.Cpu)
        {
            foreach (var sensor in hardware.Sensors)
            {
                if (sensor.SensorType == SensorType.Temperature && sensor.Value.HasValue)
                {
                    if (cpuTemp == null || sensor.Name.Contains("Package", StringComparison.OrdinalIgnoreCase) || sensor.Name.Contains("Tctl", StringComparison.OrdinalIgnoreCase))
                    {
                        cpuTemp = MathF.Round(sensor.Value.Value, 1);
                    }
                }
            }
        }
        else if (hardware.HardwareType == HardwareType.GpuNvidia || hardware.HardwareType == HardwareType.GpuAmd || hardware.HardwareType == HardwareType.GpuIntel)
        {
            foreach (var sensor in hardware.Sensors)
            {
                if (sensor.SensorType == SensorType.Temperature && sensor.Value.HasValue && gpuTemp == null)
                {
                    gpuTemp = MathF.Round(sensor.Value.Value, 1);
                }
                else if (sensor.SensorType == SensorType.Load && sensor.Value.HasValue && sensor.Name.Contains("Core", StringComparison.OrdinalIgnoreCase))
                {
                    gpuUsage = MathF.Round(sensor.Value.Value, 1);
                }
            }
        }
    }

    var json = JsonSerializer.Serialize(new { cpu_temp = cpuTemp, gpu_temp = gpuTemp, gpu_usage = gpuUsage });
    Console.WriteLine(json);
    Console.Out.Flush();
    Thread.Sleep(1000);
}
